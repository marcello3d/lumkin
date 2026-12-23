//! ES8311 codec (0x18) on I2S0: 16 kHz, 16-bit, one channel on both slots. BCLK 41, WS 43, DOUT 42, no MCLK.
use crate::{Bus, put};
use esp_hal::{Blocking, delay::Delay, dma::DmaTxStreamBuf, dma_tx_stream_buffer, i2c::master::Error, peripherals::*, time::{Duration, Instant, Rate}};
use esp_hal::i2s::master::{Channels, DataFormat, I2s, I2sTx, I2sTxDmaTransfer, TdmConfig};

pub const RATE: u32 = 16_000;
const BYTES: usize = 4096; // 128 ms
const CHUNK: usize = 256; // 8 ms
/// The most samples that can wait in the queue.
pub const MAX: usize = BYTES / 2;

pub struct Sound { run: Option<I2sTxDmaTransfer<'static, Blocking, DmaTxStreamBuf>>, since: Instant, pub gaps: u32 }

impl Sound {
    /// Starts the clocks with silence. The codec needs them before [`codec`] runs.
    pub fn new(i2s: I2S0<'static>, dma: DMA_CH1<'static>, bclk: GPIO41<'static>, ws: GPIO43<'static>, dout: GPIO42<'static>) -> Sound {
        let c = TdmConfig::new_tdm_philips().with_sample_rate(Rate::from_hz(RATE)).with_data_format(DataFormat::Data16Channel16).with_channels(Channels::MONO);
        let tx = I2s::new(i2s, dma, c).unwrap().i2s_tx.with_bclk(bclk).with_ws(ws).with_dout(dout).build();
        let mut s = Sound { run: None, since: Instant::now(), gaps: 0 };
        s.start(tx, dma_tx_stream_buffer!(BYTES, CHUNK), MAX, &mut |b| b.fill(0));
        s
    }
    fn start(&mut self, tx: I2sTx<'static, Blocking>, mut buf: DmaTxStreamBuf, want: usize, make: &mut dyn FnMut(&mut [i16])) {
        buf.push_with(|b| fill(b, want * 2, make));
        self.run = tx.write(buf).ok();
        self.since = Instant::now();
    }
    /// Tops the queue up to about `want` samples, asking `make` for each new block. Never waits.
    pub fn service(&mut self, want: usize, mut make: impl FnMut(&mut [i16])) {
        let want = want.clamp(CHUNK, MAX);
        let Some(run) = self.run.as_mut() else { return };
        // The queue is a list that ends, not a ring: once it runs dry the DMA stops and must be started again.
        if run.available_bytes() >= BYTES || (run.is_done() && self.since.elapsed() > Duration::from_millis(10)) {
            self.gaps += 1;
            let (tx, buf) = self.run.take().unwrap().stop();
            return self.start(tx, buf, want, &mut make);
        }
        loop {
            let need = (want * 2).saturating_sub(BYTES - run.available_bytes());
            if need == 0 || run.push_with(|b| fill(b, need, &mut make)) == 0 { break; }
        }
    }
}
/// Fills whole chunks only: the DMA gets a chunk when it is complete.
fn fill(b: &mut [u8], need: usize, make: &mut dyn FnMut(&mut [i16])) -> usize {
    let n = need.next_multiple_of(CHUNK).min(b.len() / CHUNK * CHUNK);
    let (_, s, _) = unsafe { b[..n].align_to_mut::<i16>() };
    make(s);
    n
}

/// Sets the codec up for playback. The clock comes from BCLK: 512 kHz x 8 = 256 x 16 kHz.
pub fn codec(b: &mut Bus) -> Result<(), Error> {
    let d = Delay::new();
    put(b, 0x18, 0x00, 0x1F)?; d.delay_millis(20);
    for (r, v) in [
        (0x00, 0x00), (0x00, 0x80), (0x01, 0xB5), (0x02, 0x18), (0x03, 0x10), (0x04, 0x10), (0x05, 0x00), (0x06, 0x03), (0x07, 0x00), (0x08, 0xFF),
        (0x09, 0x0C), (0x0A, 0x0C), (0x32, 0x00), (0x0D, 0x01), (0x12, 0x00), (0x13, 0x10), (0x37, 0x08),
    ] { put(b, 0x18, r, v)?; }
    d.delay_millis(20);
    put(b, 0x18, 0x32, 0xBF) // 0 dB
}
