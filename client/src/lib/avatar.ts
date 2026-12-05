// L'avatar du colon (D550) : un portrait illustré, le même dans le haut de l'écran et dans son
// dossier. Provisoire : choisi d'après le pseudo parmi les portraits d'équipage (docs/IMAGES.md),
// en attendant que le joueur choisisse le sien.
import charly from '../images/avatar_charly.webp';
import graham from '../images/avatar_graham.webp';
import ilsa from '../images/avatar_ilsa.webp';
import okoro from '../images/avatar_okoro.webp';
import tess from '../images/avatar_tess.webp';

const PORTRAITS = [tess, okoro, ilsa, graham, charly];

export function avatarDe(pseudo: string): string {
  let h = 0;
  for (const c of pseudo.toLowerCase()) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return PORTRAITS[h % PORTRAITS.length];
}
