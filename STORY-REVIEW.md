# Lumkin: a review of the story

Written on 22 December 2026, after reading `STORY.md` and checking it against the code. Nothing was played or run. Four region stories are built and being tested. The Amber Dunes and Croak Fen were being written while I wrote this, and I read them as they stood at 23:08. Shard Hollow is still only a plan. Where a number decides something, it was worked out from the code and says "by the numbers".

How to read this: words in "quotes" are lines for the screen, at most 40 letters each, and at most 32 for the arrow's hints. MOMO stands for whatever name the child gave. "Now" means the game as it is; everything else is a proposal.

---

## 1. The verdict

**Does it make the player want to learn the story? Not yet.** The game is warm, funny and full of good small questions (what is in the egg, how do I reach that islet, can I catch a chest with legs), and it answers those well. But its one big question, why the lamp is dark, is asked once in the first 22 seconds and never answered, not even when the lamp burns again. The seven regions never mention it, and a child who follows the arrow is not sent to them until the lamp, two races and eight buried curios are done.

The good news: the pieces of a lovely answer are already lying about in the game, and nobody has picked them up. What is missing is a few dozen short lines, five small skills, seven ways in, and one closing scene.

---

## 2. The mystery, and its true answer

There is no single mystery today. This is the one I propose. It begins in the first minute and ends in the last:

> **Where did the lamp's light go?**

Not "who put it out". A light that has *gone somewhere* is a stranger and kinder question, and a child can go and look for it.

**The true answer, in two sentences a child can retell:**

> The sky whale found a cold little egg, and the old lamp gave it all its light to keep it warm. That egg was my Lumkin!

**Why it is right for this game.** The game half says it already:

- The first thing the player ever does is keep an egg warm.
- At night the Lumkin lights the ground around it. In the code, the light it carries is called "lamp" (`game.rs:647`).
- Growing up is counted in "glow" (`game.rs:55`).
- The hidden sparks are described there as "the lamp's lost sparks" (`finds.rs:1`).

**And the Mopes?** Every evening the lamp used to say good night, and seven lights far away answered. When it went dark, nobody said it any more. **A Mope is a good night that nobody said.** That is why it comes close, sighs, and only wants its note. The Great Mope is the biggest of all: the lamp's own good night, waiting on the tower.

**The wrong guess on purpose.** For most of the game the Great Mope looks like the one who did it. It did not. It was keeping the lamp company.

**One thing to take care of.** A child could feel sorry that the lamp went dark for the egg. So the answer always comes with this, shown and not only said: a light you share does not get smaller. The player sees it early, when the Lumkin lights the Keeper's cold lantern and stays just as bright.

### The one thread that ties it all together

1. Every evening the old lamp said good night, and seven lights answered.
2. One cold night it gave all its light to an egg. Nobody far away knew why it went dark.
3. So the good nights stopped, and the ones nobody said became Mopes.
4. The egg hatches. The Lumkin learns the lamp's songs, one stone at a time.
5. On the way it visits seven neighbours. Each saw one thing that night.
6. Each one it helps lights a light again, which can be seen from home.
7. The lamp burns again, but in the Lumkin's own colours. Why?
8. When all seven lights are back, the Lumkin says good night, and the whole land answers.

---

## 3. How the land opens

### The shape of the quest

```
 egg -> first song -> Sun Coin -> SOFT FEET (Miss Fern)
                                      |
                              THISTLEDOWN (Crumb)          the early region
                                      |
                      "one bun for Gale, one for the Keeper"
                       |                              |
                 CLOUD MANE (Gale)          LITTLE SUNRISE (the Keeper)
                       |                       |              |
                   HIGHCRAG                GLASSMERE       DEEPWOOD
                                                              |
                                                      POP-UNDER (the Nibs)
                                                              |
                                                         AMBER DUNES

 At home, side by side with all that, in the order the arrow has now:
 songs 2 to 5, coins 2 to 6, seven moonseeds, full-grown
                                      |
                        THE LAMP and the GREAT MOPE
                                      |
                            LONG HUM (the Great Mope)
                              |               |
                         CROAK FEN      SHARD HOLLOW

 lamp lit + all seven stories -> SAY GOOD NIGHT -> the ending
```

**How much choice there is.** "The road to the lamp" means the songs, coins and moonseeds at home.

| Moment | Where the player can go next |
|---|---|
| Up to the Sun Coin | one clear road, while the child learns the game |
| After Soft Feet | Thistledown, or on with the road to the lamp |
| After Thistledown | Highcrag, Glassmere, Deepwood (after a short bun errand), or the road to the lamp |
| After any one of those | at least one more region, and the road to the lamp. Deepwood adds the Amber Dunes |
| After the lamp | Croak Fen, Shard Hollow, and any region left over |
| Near the end | the last region, then only the tower. It narrows by itself |

If a child does all five early regions first, the road to the lamp is the only way on for a while. It is still several things in one: songs, coins and seeds.

**No order leads to a dead end.** Every skill is taught in a place that can be reached without that skill, by someone who can always be found (Gale wanders, but she is on the map). Croak Fen and Shard Hollow need the lamp first, so the seventh story can never end while the lamp is dark, and the ending cannot come too early.

### The five skills

The five are things the Lumkin learns to do. The left hand has E and the notes and the right hand has the arrows, so all of them can be done while walking (`device/src/keys.rs:68`).

| Skill | What the player does | Who teaches it, and how | The first time it works |
|---|---|---|---|
| **Soft Feet** | hold E and walk: tiptoe | **Miss Fern**, any time after the Sun Coin. The class is napping. "Shh! Hold E and walk on soft feet". Cross the room without waking the two pupils. Run, and they sit up, giggle and lie down again | the thistle fluff at Thistledown lies still as you tiptoe through |
| **Cloud Mane** | on Gale: leap, and keep holding Z | **Gale**. Crumb's bun is for her. "Munch! Gale wants to show you something". On the next leap with Z held, she breathes in the wind and her mane swells into a big round cloud | the mountain's breath goes into her mane. On the far side she sneezes a tiny storm |
| **Little Sunrise** | stand still and hold E for a second: the Lumkin shines for half a minute | **The Keeper**. Crumb's other bun is for them. "Yum! But my lantern has gone cold". Stand close and shine: the lantern lights, and the Lumkin is as bright as before | ferns open, or wool-thick mist draws back, in a ring round the Lumkin |
| **Pop-Under** | leap, then press E in the air: dive into soft ground and pop up a few steps on | **The Nibs**, when their story is over. "Do it like us! Leap, then press E". They dive into a heap of leaves and come up wearing them | under the sliding sand of the Dunes, where it lies still |
| **Long Hum** | hold one note key down | **The Great Mope**, once it is happy. It hums one long note. "Hold one key down. Hum with it!" It stays by the tower, so the lesson can always be had again | in Croak Fen: you cannot yawn while you hum |

One tap of E on nothing makes the Lumkin hop for joy now (`game.rs:306`). That can stay: only *holding* E is new.

**Where else each skill is a pleasure.** Most of these use things that are already in the game.

| Skill | On the old isle | In the regions |
|---|---|---|
| Soft Feet | the two chests with legs do not hear you: "It never heard you! Clever paws". Sparks that like you to sit still also come out for soft feet | tiptoe up to Titter in Deepwood: "Oh! I did not hear you at all!" |
| Cloud Mane | on the windy hill Gale breathes in, and the giant kite sinks to the grass with three bells on its tail | at Crumb's windmill the sails stop, and then whirl: "Hold on to your buns!" |
| Little Sunrise | sparks that glow at night also come out by day. Shine at the tower, and the little window blinks back | in Shard Hollow all the crystals throw your colours about |
| Pop-Under | dive at "hot!" and pop up wearing the curio. The three burrows of the third week link up all year, so they become short cuts | in the leaves of Deepwood, and in snow anywhere: you come up with a snow hat |
| Long Hum | hum beside a springcap and it throws you twice as high, up to the sparks that float. Hum at a stone you know and it plays its song for you | Nana Burr's Nibs hold the note with you, in three voices |

### The seven ways in

Each obstacle is a ring round its region. The top of the region's landmark shows above it, and it can be half seen through.

| Region | What is in the way, and what you see | The kind line that turns you back | Skill, and its teacher | Who or what hints at it | What is learned inside |
|---|---|---|---|---|---|
| **Thistledown** | thistles taller than Gale, in a drift of white fluff that rises when anyone runs or flaps. Petal sails turn above it | "Achoo! Running stirs up the fluff" | Soft Feet: Miss Fern | Miss Fern: "Thistle fluff hates running feet" | the lamp *hummed* before it went dark |
| **Highcrag** | the mountain breathes. A long cold breath rolls down with snow in it. Someone waves on the top | "Whoosh! The mountain breathes out" | Cloud Mane: Gale | Crumb: "Gale can eat wind, if she has a bun" | it was not the wind |
| **Glassmere** | white mist as thick as wool. A gold light and a reed hat show through it | "Boing! This mist is thick as wool" | Little Sunrise: the Keeper | the Keeper: "Mist is shy of a warm light" | the whale flew low that night |
| **Deepwood** | ferns as tall as the trees, curled shut. They think it is night. The hollow tree glows behind them | "Shh. The ferns think it is night" | Little Sunrise: the Keeper | the Keeper: "Ferns only open when the sun is up" | something small and round lay in the cold |
| **Amber Dunes** | the sand flows outwards all round, like a slow slide. The golden ball glints beyond | "The sand slides! Back you go, whee!" | Pop-Under: the Nibs | Nana Burr: "Sand is still, deep down. Ask a Nib" | when it happened |
| **Croak Fen** | the pools yawn, one after another, and yawning is catching. Bulrushes nod in the haze | "Yaaawn... your feet turn back to bed" | Long Hum: the Great Mope | Miss Fern: "Who can hum and yawn at once? No one!" | what a Mope is |
| **Shard Hollow** | the crystals ring so loudly that the air shivers. They shine all the brighter | "So loud! It hums you right back out" | Long Hum: the Great Mope | a letter floats over the crystals, as over a Mope: hum that very note | where the light went |

These differ on purpose: a sneeze, a push, a bounce, a hush, a slide, a yawn, a shiver. Each can be funny the first time it stops you.

### How the obstacles can work, honestly

- **One shared rule, seven looks.** The builder of Highcrag already wrote what is needed: a soft limit that takes away outward speed near the rim of the land (`lanes/a/.../crag.rs:55`). Turned round, it becomes a ring that takes away *inward* speed and drifts the pet back out. It ignores height, so it works on foot, on Gale and in the air alike.
- **Size.** Start half a metre outside the region's edge and make it two metres wide. By the numbers this just fits: Amber Dunes and Shard Hollow are only 5 metres apart. At Highcrag start one metre outside, because Wick's first rising wind stands at the very edge. Between the rings and the old isle there is always room to walk round. The great ring path is cut at each closed region, and the open meadow leads past.
- **The whale.** Its round passes over all seven regions, 40 metres from the middle. That is a gift: the child looks down into places that are still closed. But hopping off would land inside. So over a region that has never been entered, whoever comes down from the sky drifts gently outside before landing. On its back, nothing changes.
- **From inside.** The ring only ever slows someone going *in*. Whoever is inside, however they got there, can always walk out, and standing inside counts as having entered, so they may come back too.
- **Winter, night, sound.** None of the seven is made of water, so ice changes nothing. None depends on the hour. The hum obstacle shows its note as a letter, so it can be played in silence.
- **Once is enough.** Getting through a ring one time opens it for good. This matters most at Highcrag: otherwise a child could glide off the mountain, leave Gale at the top, and never get back in. The look can stay until the story ends, only calmer; then the fluff settles, the ferns stay open and the pools sleep.
- **After a restart.** Region stories start again now, on purpose. Even if the skills did too, nobody would be locked out, because every teacher can be reached again. It would still be kinder to remember them. There are exactly five unused places in the save, beside the season and the lamp (`game.rs:104`).
- **Cost.** At most about 24 soft dots or ten big leaves in view at once. From far away a few pale discs are enough, as the mist of the fen is drawn now (`wide.rs:151`).

### Does each story still work at the point where it opens?

Wings come when the glow passes 22 (`game.rs:154`). By the numbers, the shortest way to each region gives:

| Region | Its story needs | What the player surely has | To change |
|---|---|---|---|
| Thistledown (built) | nothing | Sun Coin, Soft Feet | Nothing breaks. Gale waits outside the first time. On foot the round of buns is about 30 metres, so a minute is plenty |
| Highcrag (built) | first wings, for "hold Z to glide" | glow of at least 23: wings | nothing. The line that was untrue for a very small Lumkin becomes true |
| Glassmere (built) | nothing | Little Sunrise | two lines: see finding 9 |
| Deepwood (built) | nothing | Little Sunrise | add the short diving lesson at the end |
| Amber Dunes (being written) | nothing. The draft is made to work even without wings | glow of at least 26: wings | nothing. Let the wind stay for those who fall |
| Croak Fen (being written) | five notes | all five songs, full-grown | change the choir's tune to one the player knows: see finding 8 |
| Shard Hollow (planned) | nothing | all five songs, full-grown | give Glint a wish: see finding 8 |

The sum for Highcrag: the Sun Coin's mission gives 8, Miss Fern's lesson 3, Crumb's story 6, Gale's bun 6. For the Dunes: 8, 3, 6, then the Keeper's lesson 3 and Deepwood 6. The two lessons and the bun are new, so whoever builds them must give at least that much.

### The arrow

The arrow should take turns: **a song, a coin, a land**. One rule does it. When a region is open and fewer stories are finished than coins are found, point to the nearest open region. Once the lamp is lit, point there anyway. The child can always go elsewhere.

| Step | The arrow says |
|---|---|
| after the Sun Coin | "Miss Fern has a secret. Shh!" |
| then | "Soft feet through the fluff" |
| the two buns | "Gale smells a bun! Go to her" and "The Keeper would love a bun" |
| Highcrag | "Leap with Gale into the wind" |
| Glassmere, Deepwood | "Shine at the woolly mist", "Shine at the sleepy ferns" |
| Amber Dunes | "Pop under the sliding sand" |
| the lamp | "Play Lantern Lull at the lamp tower" (as now) |
| Croak Fen, Shard Hollow | "Hum past the yawning pools", "Hum along with the crystals" |
| the ending | "To the tower! Say good night" |

Races, curios, favours and sparks come after the ending, or whenever the child likes.

---

## 4. The clue trail

Twelve clues. The seven neighbours each saw **one thing** on the night the lamp went dark. No line leans on another, so they make sense in any order. Each is said just after the neighbour's thanks, and again whenever you talk to them, so none can be missed.

| # | Where | What is seen or said | What it makes you wonder | Which later moment answers it |
|---|---|---|---|---|
| 1 | above the lamp tower, first minute | a grey cloud asleep on the tower. Go near: "The cloud on the tower opened one eye" | Did *that* put out the lamp? | clue 9: it was keeping the lamp company |
| 2 | the Keeper, who calls it out the first time you pass, five steps from where the game begins | "The light is gone. I looked everywhere!" | Can a light *go* somewhere? | clue 11, and the ending |
| 3 | the Keeper, when your Lumkin lights their lantern | "Oh! So THAT is where it... never mind!" | What do they know about my Lumkin? | the ending, shot 4 |
| 4 | Thistledown, Crumb, who bakes at night | "The lamp hummed before it went dark!" | You hum when you are happy. Why was it happy? | the ending, shot 3 |
| 5 | Highcrag, Wick, who knows every wind | "No wind blew that night. Not a puff!" | Then what was it? | clue 11 |
| 6 | Glassmere, Ollo, who watches the water | "The sky whale flew low that night!" | What was it doing here? | clue 7, then the ending |
| 7 | Deepwood, Nana Burr, with her spectacles | "A small round thing lay in the cold" | What small round thing? | clue 8 |
| 8 | Amber Dunes, Oona Slow, who remembers the time at last | "It went dark the night your egg came" | Is it about *us*? | the ending |
| 9 | the tower, when the lamp is lit | "But look! It shines in YOUR colours!" | Whose light is that? | clue 11, and the ending |
| 10 | Croak Fen, Bulla | "A Mope is a good night nobody said" | Who stopped saying good night? | the last thing you do |
| 11 | Shard Hollow, Glint. The crystals show a spark that sinks into something round | "It did not go out. It went IN." | Into *what*? | the ending, shot 3 |
| 12 | the seventh story is done, and all seven far lights blink | "All seven lights! Now say good night" | What happens when I do? | **this leads into the ending** |

**Why it holds in every order.** Clues 4 to 8 are open before the lamp and 10 and 11 only after it, so the two strongest always come late. Clue 8 lies behind Deepwood, so "a small round thing" always comes before "your egg", and the child puts the two together without being told.

**The first minute.** Change one of the six opening lines: after "The old lamp tower went dark." say "Where did its light go?" "Help your Lumkin light it!" stays.

**A page to look back on.** The page "THE WIDE LAND" can show each finished region's sentence in that region's colour, instead of "all done". All seven are short enough for one row.

### "Wait, what?"

1. The cloud on the tower opens one eye.
2. The Keeper stops in the middle of a sentence.
3. The lamp burns in your own colours, and the gloomy giant curls up beside it like a cat.
4. "It did not go out. It went IN."

### "I knew it!"

1. "The night your egg came."
2. The choir's lost tune in Croak Fen is Lantern Lull, and *you already know it*.
3. The memory of that night shows the spot where the game began.
4. The Great Mope was never bad.

### Does every visit end with an open question?

Now: hardly ever. After the first song the arrow only offers the next errand. With the trail, a visit of ten to twenty minutes ends about here. (The lengths are a guess from the number of things to do; try them with the child.)

| Visit | What happens | The question to go to bed with |
|---|---|---|
| 1 | egg, first song, first Mope, Sun Coin, Soft Feet | Is that cloud asleep? What is behind the fluff? |
| 2 | Thistledown, the two buns | What did the Keeper nearly say? |
| 3 | song, coin, Highcrag | If it was not the wind, what was it? |
| 4 | song, coin, Glassmere | What was the whale doing here? |
| 5 | song, coin, Deepwood, Pop-Under | What was that small round thing? |
| 6 | the islet and the whale, Amber Dunes | *My* egg? |
| 7 | last coins, moonseeds, the lamp | Why is it my colour? Why does nobody answer? |
| 8 | Croak Fen or Shard Hollow | Went into what? |
| 9 | the last region, the ending | none. Sleep well |

---

## 5. The ending

### What starts it

Both things: **the lamp is lit and all seven stories are done.** Because two regions open only after the lamp, the seventh story is always the last step. It cannot come too early.

It cannot be missed. The seventh neighbour says their own thanks and their clue first; now they are cut off at once. Then all seven far lights blink. "All seven lights! Now say good night" appears, the arrow turns gold and points home, and every neighbour you meet says "Go on ahead! I am right behind you". It waits for as long as the child likes, and if they stop halfway they can begin again. At the tower: "E: say good night". If it is day, the sky glides to dusk, as it already does for the Great Mope.

### The last thing the player does

The Lumkin flutters up to the lantern. The view looks out over its shoulder, across the dark land. The staff with the coloured notes appears, just as at the first humming stone.

> "Say good night with the lamp"

The tune is **Lantern Lull**, the song that woke the Great Mope. Its six notes are shown, so nobody has to remember them.

- **Each right note is answered.** The beam swings to one region, its light flares, its name shows softly, and the same note comes back from far away. The order is the great ring: Highcrag, Thistledown, Deepwood, Croak Fen, Amber Dunes, Shard Hollow.
- A wrong note only brings "Nearly! Listen once more", as now. The lights that are lit stay lit.
- After six notes one light is still missing. "One more. Hold any note you like"
- **The player chooses the note and holds it.** That long hum is their own good night. Glassmere's paper lamps come on one by one, for as long as the key is held.

So the child ends the game with the five notes they had from the start. The first time they played this tune, one gloomy cloud answered. Now the whole land does.

### The closing scene, shot by shot (about 80 seconds)

| Shot | Seconds | What is seen | What is heard | What is said | Pays off |
|---|---|---|---|---|---|
| 1 | 0 to 8 | the slow turn round the tower the game has now, with seven lights on the horizon | seven notes, one after another, then together | "And the whole land said good night" | clues 10, 12 |
| 2 | 8 to 20 | the view turns to the sky whale, as it does when it is called. It comes in low, with seven small shapes on its back | the whale's long call | "Look who is coming to supper!" | clue 6 |
| 3 | 20 to 38 | a pale fade: *that* night. The old lamp burns gold. The whale hangs beside the tower. A small dark egg lies on the grass, on the very spot where the game began. Gold sparks stream down from the lamp to the egg. The lamp dims, humming, and the egg begins to glow | Lantern Lull, slow, on chimes; at the end only its last note | "The whale had found a cold little egg", then "The lamp gave it ALL its light" | clues 2, 4, 7, 8, 11 |
| 4 | 38 to 48 | fade back. On that same spot sits your Lumkin, glowing softly | the four hatching chimes | "That egg was MOMO!", then "And YOU kept it warm, key by key" | clue 8, and the first minute |
| 5 | 48 to 58 | the Keeper holds up the lantern beside the Lumkin and the lamp. All three are bright | two warm notes | "I never thought to look in an egg!", then "Share a light, and both are bright!" | clues 3, 9 |
| 6 | 58 to 70 | in front of the tower: Wick, Ollo, Nana Burr with the Nibs, Oona Slow, Crumb, Bulla and Glint, with Miss Fern, Mr Moss, Pip and Gale. The Great Mope giggles above them. All around, Mopes turn gold and float up like lanterns | the choir's tune over everything | "Good night, Mopes! Good night, all!" | clues 1, 10 |
| 7 | 70 to 80 | the view draws back and up to the picture of the title screen, now by night: the land in the clouds, the lamp burning, seven small lights, and the whale crossing the moon | wind, and one last chime | **"The End"** | the first picture of the game |

**Why the last picture matters.** It is the view the child saw before pressing the first key. Then the tower was dark. The child sees what they changed without a word.

**What it uses.** All of these exist: the turn round the tower, the turn towards the whale, the fades, the egg, the whale, the Mopes, the sparks and the chimes. New are the far lights (one glow each), a way to draw each neighbour outside their own region, and the order of the shots. Never show more than three or four neighbours large at once. In shot 6 let the view pass along them, and use the simple far shapes for the rest.

**How it should feel.** First proud (I did that), then a small shiver (*that* was the egg?), then warm. Nobody is lost, nobody leaves, and the last thing that is explained is that the child helped before they even knew there was a story.

### The credits

Any key after "The End" shows one quiet page over the same picture:

> "LUMKIN"
> "with MOMO, Gale and the Keeper"
> "Miss Fern, Mr Moss and Pip"
> "Wick, Ollo, Nana Burr and the Nibs"
> "Oona Slow, Crumb, Bulla and Glint"
> "one Great Mope and many small ones"
> "Made by" (the family writes its own names here)
> "Thank you for keeping the egg warm"

### Afterwards

The next key brings a new morning at home, with everything kept.

- **The title screen** shows the lamp and the seven lights from then on.
- **Mopes come glad.** They are golden, they still show a note, and they only want to say good night with you: "Good night to you too! 2 bells". The daily wish about Mopes still works.
- **Someone visits.** Each evening another of the seven sits by the fire at home, with one new line.
- **The Great Mope** sleeps beside the lamp. Hum, and it hums back.
- The arrow offers what is left: stars, curios, favours, sparks. "You are a champion!" comes only when those are truly done.
- The ending can be seen again: "E: say good night" stays at the tower.

### For a player who never finishes everything

There are three smaller stopping points.

1. **After every region:** its light comes on and can be seen from home at night. A visit always changes the picture.
2. **At the lamp:** make this a true small ending of about 25 seconds, not a line and a race. The Great Mope smiles at full size and curls round the lantern. "The lamp is alight again!" The Keeper: "But look! It shines in YOUR colours!" Then "Good night, MOMO", and a moment of quiet. A child who stops here has finished something. Only then comes the new question: "Seven lights used to answer. I see 3" (the number is always the true one, from 0 to 5), and "Ask them what they saw that night!"
3. **On the title screen,** which also returns after three quiet minutes: the lamp and as many lights as have been found.

---

## 6. The three changes that would help most

1. **Give the lamp its answer and spread it out.** Seven sentences from the seven neighbours, two from the Keeper, and a sleeping cloud on the tower. That is mostly text, and it turns errands into a search. If only one thing is done, do this.
2. **Bring the wide land into the middle of the game.** Now the arrow offers it after eight curios. Let the land open through five skills, and let the arrow take turns: a song, a coin, a land.
3. **Build the ending, and mend the lamp scene on the way.** The Great Mope must not vanish, the Keeper must say something, and the race must wait.

---

## 7. The other questions, answered

**Does it begin with a clear wish?** With a wish, yes: "Help your Lumkin light it!" With a reason, no. Nobody minds that the lamp is dark. The Keeper should mind.

**Does each part follow from the one before?** Now it is "and then": songs, and then coins, and then seeds, and then the lamp. With the thread above:

- The lamp is dark, **therefore** the Lumkin learns its songs and brings it moonseeds.
- **But** nobody can say where the light went, **therefore** it asks the neighbours who saw that night.
- The lamp burns again, **but** in the wrong colours, and no one answers.
- **Therefore** the last lights must be found.
- All seven shine, **therefore** someone must say good night.

**Do the seven stories belong to the tale?** Not now. Each is charming and could be in any game. One sentence each, and a light that comes on, is enough to bring them home.

**Is the finale earned?** The copying of tunes at the tower is. You win with what the first stone taught you. What follows it is too small.

**What is the right order between the lamp and the wide land?** Neither first. Up to five regions before the lamp, two after it. Now the arrow says the lamp, then two races, then the Keeper, then eight curios, and only then a region (`fun.rs:217` to `225`).

**Who has a want and a voice?** Wick, Ollo, Nana Burr, the Nibs and Crumb do, clearly. So does the Keeper, once they may speak about the lamp. Pip does until the missions end. Miss Fern and Mr Moss become one person after the sixth coin. Nobody needs to go.

**Does anything feel borrowed?** The people, places and lines feel like the game's own. Three things to watch:

- **Songs that turn the day or call a friend** are the part that will most remind a grown-up of other adventures. The idea that the songs *are* the lamp's good night makes them Lumkin's own. Lean on that.
- **A whale and an egg in one story** also exist elsewhere. Keep to what is ours: the whale is awake, it only found the egg, and the light is a gift. No dreams, and nobody asleep inside the egg but the Lumkin.
- **"The light was inside you all along"** is a well-worn moral. Never say it. Show the egg, and let the child say it.

For the same reason I left out a storm of sand and a mist or a wood that turns you in circles. They are natural ideas, but others have used them.

---

## 8. Findings, by weight

### Big

**1. The biggest question is asked and dropped.**
*Where:* the opening, the lamp scene. *Evidence:* "The old lamp tower went dark." (`game.rs:789`) is never followed up. Lighting the lamp says only "The lamp is alight again!" (`game.rs:467`).
*Fix:* the mystery and clues above. First of all the Keeper's "The light is gone. I looked everywhere!"

**2. The wide land comes far too late, and then all at once.**
*Where:* the arrow. *Evidence:* a region is only suggested after the lamp, both races, the Keeper's map and favour, and all eight curios (`fun.rs:219` to `225`). At the same time all seven are open from the first minute.
*Fix:* section 3. If the skills must wait, at least move the regions up above the races, as soon as their stories are joined in.

**3. The lamp scene fizzles.**
*Where:* the tower. *Evidence:* the Great Mope is drawn only while the tunes are being copied (`fun.rs:289`), so it is gone the moment the third one is right. The Keeper, a few steps away, says nothing. Eight seconds later the screen says "Ride Gale: win a star!"
*Fix:* keep the Great Mope beside the lantern, light the lamp in the colours of the Lumkin's wings, add the Keeper's two lines, and hold back the next hint for 25 seconds.

**4. The seven stories are loose errands.**
*Where:* all regions. *Evidence:* no line in the four built stories or the two drafts mentions the lamp, the Mopes or that night. Each ends inside its own region.
*Fix:* one sentence each (clues 4 to 8, 10, 11), and one light each that can be seen from home.

**5. There is no ending, and the nearest thing to one interrupts a friend.**
*Where:* the end of the seventh story. *Evidence:* "The whole land is singing! 20 bells" is written over the neighbour's thanks at once (`tales.rs:45`). No singing is heard.
*Fix:* section 5. Until then, wait six seconds before that line.

### Medium

**6. The Keeper is the heart of the story and never says so.**
*Where:* beside the tower. *Evidence:* a note in the code calls them the kid "who minds the lamp tower" (`models.rs:625`). On screen they only trade favours and scarves. Right after the lamp, "Tell the Keeper it is done!" may appear and mean a favour.
*Fix:* clues 2, 3 and 9. Change that hint to "Favour done! Tell the Keeper".

**7. Nobody says what the lamp needs.**
*Where:* moonseeds, tower. *Evidence:* songs, seeds and growth are all required (`game.rs:464`). If one is missing, Lantern Lull at the tower is only a nap (`game.rs:480`).
*Fix:* the Keeper: "Lamps eat moonseeds. Find all seven!" Too early at the tower, before the nap: "The lamp is still hungry..." or, if only growth is missing, "Grow a little more, then try again".

**8. The same task too often.**
*Where:* stones, Mopes, the Great Mope, Croak Fen, Shard Hollow. *Evidence:* all ask you to repeat a pattern, and nearly every region counts to three.
*Fix:* In Croak Fen the draft gives the choir a tune of its own (S F, F S D, D G F A). Give the three singers two notes each of Lantern Lull instead (G F, S D, A A). That means changing the tune, its timing and the letters in their lines, best done now while it is being written. As they join up, the child recognises it: "Wait... you KNOW this song!" Shard Hollow is not begun. There, copy the path of the light and not random patterns, and give Glint a wish: "I lost my best picture. Help me see it?"

**9. Lines that can be untrue.**
*Where:* several. *Evidence and fix:*

- You can touch a lamp before you meet Ollo, and later read "Here comes Ollo's raft". Change it to "The isle glows! Look, here comes a raft".
- A favour can be done before the Keeper has asked for it (`game.rs:435`). Count it only after they have asked.
- "You are a champion!" can appear with favours and stars still open. Check those first.
- The big map names all seven regions while "THE WIDE LAND" hides them (`game.rs:849`, `tales.rs:74`). Show "? ? ?" on the map as well, until the player has stood at the obstacle.

**10. A story about songs begins in silence.**
*Where:* the first screen. *Evidence:* sound starts off (`game.rs:93`). The choice is a small line in a corner.
*Fix:* on the egg page add "It hums! M: hear it". A child will press M for that. For family peace, off can remain the start.

### Small

**11. Two gusts of wind, one day.**
*Where:* Highcrag, Glassmere. *Evidence:* "A gust tore off my streamer's tails!" and "Wind took my 3 lamps! Swim to them?" It feels like the same story twice, and blurs Wick's clue about the wind.
*Fix:* Ollo: "My 3 lamps drifted off! Swim to them?"

**12. Miss Fern and Mr Moss turn into one person.**
*Where:* after the sixth coin. *Evidence:* they share the same four lines (`game.rs:378`). Pip falls silent.
*Fix:* two lines each of their own. Miss Fern talks about the class: "The class wants to hum with you!" Mr Moss wonders: "Why do bees hum? I think they are happy" (which quietly helps clue 4). Pip talks about food: "I sold the whale a cheese once".

**13. Bells lose their meaning.**
*Where:* everywhere. *Evidence:* food costs 1 to 4, a scarf 10, and the count stops at 99. After that, every prize of bells is nothing.
*Fix:* once Glassmere is done, Pip sells paper lamps for the garden at home, 15 bells each, up to six. The lamp already exists in Ollo's file. Bells never open a region.

**14. A friend disappears without a word.**
*Where:* the end of the second week. *Evidence:* the tiny friend is only drawn in that week (`game.rs:699`). In a story where nobody is lost, a child will ask.
*Fix:* let it nap by the nest in the other weeks, and say once: "Your tiny friend naps by the nest now".

**15. Names that trip each other up.**
*Where:* Deepwood, Croak Fen, Thistledown, Glassmere. *Evidence:* Nana Burr's three are the Nibs, and a singer in Croak Fen is called Nib ("I am Nib! Small, but so loud!"). One of the Nibs is called Tuft, and so is a neighbour in the notes for Thistledown. "The isle" means home in one place and Ollo's island in another.
*Fix:* call the singer Midge, and the neighbour Teasel, before that name reaches the screen. In Ollo's lines say "island".

---

## 9. What works, and should stay

- The egg. Twenty taps, a wobble, a burst of light. It is the best opening the game could have, and the ending is built on it.
- Listening and playing back. It is one idea, taught in the first song and used right to the end.
- Mopes as they are now. They come close, sigh and wait. Nobody takes anything.
- The chests with legs, and "It is getting tired..."
- Kindness when something goes wrong: "Hihi, all cold! Crumb bakes new ones".
- The Nibs. Three characters in three sentences.
- Regions that stay changed after you help.

---

## 10. What was corrected in STORY.md

- Deepwood and Thistledown are no longer plans. Both are built and being tested, so their sections now tell the real stories with their real lines.
- The Amber Dunes and Croak Fen now have first drafts. Their sections tell what the drafts do, marked "being written".
- The first Mope comes after about 40 seconds at the earliest, not 24.
- Both maps show the moonseeds once all five songs are known, not only the close-up one.
- On Highcrag only the first two tails caught in the air earn a bell.
- The two people called Tuft, and the Nib beside the Nibs, were added to the list of things to watch.
