// D1906 : les quatre polices de tous les écrans se demandent dès la première ligne de la page. Sans cela, le texte se dessinait
// d'abord avec une police de Windows, que le navigateur doit aller chercher (un dixième de seconde, quatre sur un vieil
// ordinateur), puis une seconde fois avec la bonne.
const DEVANT = ['rajdhani-latin-600-normal', 'rajdhani-latin-700-normal', 'exo-2-latin-400-normal', 'share-tech-mono-latin-400-normal'];

export const policesDevant = {
  name: 'polices-devant',
  transformIndexHtml: {
    order: 'post',
    handler(html, { bundle }) {
      if (!bundle) return html;
      return DEVANT.map((nom) => {
        const fichier = Object.keys(bundle).find((f) => f.endsWith('.woff2') && f.includes(`/${nom}-`));
        if (!fichier) throw new Error(`police introuvable : ${nom}`);
        return { tag: 'link', attrs: { rel: 'preload', href: `/${fichier}`, as: 'font', type: 'font/woff2', crossorigin: true }, injectTo: 'head' };
      });
    },
  },
};
