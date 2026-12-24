#!/bin/zsh
# The quick tests, four at a time: check.sh. Whatever is not in order is printed.
cd "$(dirname "$0")"; S=${SIM:-target/look/lumkin-sim}; O=${OUT:-shots}; mkdir -p $O; T=(sights tale keep ways ground barge mope cocoon islet shop savekey lines rude ending idle)
print -l $T | xargs -P 4 -I{} sh -c "O=$O; perl -e 'alarm 170; exec @ARGV' $S {} > $O/{}.txt 2>&1; echo \$? > $O/{}.code"
for t in $T; do echo "== $t (exit $(cat $O/$t.code)): $(tail -1 $O/$t.txt | cut -c1-170)"; grep -E "BAD|WRONG|wrong:|panicked|not finished|failed [1-9]|NOT" $O/$t.txt | head -6 | cut -c1-220; done
