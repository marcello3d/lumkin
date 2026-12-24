#!/bin/bash
# The quick tests on both versions, six at a time: check.sh [test ...]. Prints whatever is not in order, and ends with an error if anything is.
# Known: "ending" counts too many triangles in one scene, and on the Playdate "cocoon" and "ending" compare pictures in a way that is only right on the Cardputer. The Playdate has no save key.
cd "$(dirname "$0")/.."; export O=shots/check; rm -rf $O; mkdir -p $O
T=${*:-tale keep ways ground barge mope cocoon islet shop savekey lines rude ending idle}
one() { v=${1%:*}; t=${1#*:}; b=target/release/lumkin-sim; [ $v = playdate ] && b=target/mono/release/lumkin-sim; s=$SECONDS; perl -e 'alarm 170; exec @ARGV' $b $t > $O/$v-$t.txt 2>&1; echo "$? $((SECONDS-s))" > $O/$v-$t.code; }; export -f one
for t in $T; do echo cardputer:$t; [ $t = savekey ] || echo playdate:$t; done | xargs -P 6 -n 1 bash -c 'one "$0"'
bad=0; for t in $T; do for v in cardputer playdate; do f=$O/$v-$t; [ -e $f.txt ] || [ $v$t != playdatesavekey ] || continue; read -r code secs < $f.code || code=none; w=$(grep -E "BAD|WRONG|wrong:|panicked|not finished|failed [1-9]|NOT" $f.txt | head -4 | cut -c1-220)
  echo "$v $t: exit $code, ${secs}s, $(tail -1 $f.txt | cut -c1-130)"; if [ "$code" != 0 ] || [ -n "$w" ]; then bad=$((bad+1)); echo "   LOOK: $w"; fi; done; done
echo "$bad to look at"; [ $bad = 0 ]
