		/* What runs together lies together. The chip keeps 4 KB of code close by, and two places 2 KB apart push each other out: a loop spread over
		   the program takes up to twice as long, differently in every build. Each group here is a loop; it fits as long as it stays under 4 KB. */
		. = ALIGN(32); *(.text.*4mono*5scene*) *(.text.*4mono4fine*)
		. = ALIGN(32); *(.text.*5crisp4Over3row*) *(.text.*5crisp4Over5fetch*) *(.text.*5crisp4Over5shade*)
		. = ALIGN(32); *(.text.*4reel5paint*) *(.text.*4reel4mend*)
		. = ALIGN(32); *(.text.*3gfx*3Gfx8tri_mode*) *(.text.*4grey*5Paint3tri*) *(.text.*4grey*4Tone2of*) *(.text.*4grey*3Row4mend*) *(.text.*4grey*5Paint4thin*) *(.text.*4grey*5Paint5glaze*) *(.text.*4grey*5Grain*)
		. = ALIGN(32); *(.text.*4reel7project*) *(.text.*4reel4pick*)
		. = ALIGN(32); *(.text.turf*) *(.text.*4turf7measure*) *(.text.*4turf5paint*) *(.text.*4turf*3Run4fill*) *(.text.*4turf4torn*) *(.text.*4turf4pool*) *(.text.*4grey*4Tone4soft*)
		. = ALIGN(32); *(.text.*5audio4sing*) *(.text.*5audio3osc*) *(.text.*5audio4hiss*) *(.text.*5audio*4Pool6blocks*) *(.text.*5audio*5Synth6blocks*) *(.text.*5audio*5Synth3mix*)
		. = ALIGN(32); *(.text.*5props3row*) *(.text.*5props4oval*) *(.text.*5props4lump*) *(.text.*5props*3Lit4ramp*) *(.text.*5props4post*) *(.text.*5props*3Lit4flat*)
		. = ALIGN(32); *(.text.*4yard6leaves*) *(.text.*4yard5paint*)
		. = ALIGN(32); *(.text.*4reel6corner*) *(.text.*4reel3put*) *(.text.*4reel6colour*) *(.text.*4reel3tri*) *(.text.*3gfx*3Gfx7project*) *(.text.*3gfx*3Gfx5shade*)
