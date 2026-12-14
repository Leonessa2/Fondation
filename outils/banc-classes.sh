#!/bin/sh
# Usage : banc.sh "PRIX" "PV"
cd /code
for b in 40000 120000; do PRIX="$1" PV="$2" BUDGET=$b cargo test -q -p moteur --lib banc_des_classes -- --ignored --nocapture 2>&1 | grep -B10 -A10 ' buggy chass' | grep -v "^test\|^\.$\|^budget"; done
