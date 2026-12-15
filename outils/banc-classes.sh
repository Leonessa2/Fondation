#!/bin/sh
# D1108 : le banc d'équilibrage des classes, sol contre sol, air contre air, et contre un bâtiment (colonne « siège »).
# Usage : banc-classes.sh ["maraudeur:magique/moyenne/3/9,…"] (classes d'essai : attaque, armure, points d'attaque, de défense).
cd /code
CLASSES_ESSAI="$1" cargo test -q --release -p moteur --lib banc_des_classes -- --ignored --nocapture 2>&1 | grep -v "^running\|^test \|^\.$\|^$"
