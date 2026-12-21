// Les alertes sur l'appareil, jeu fermé (D1444). L'envoi reçu est vide : il réveille l'appareil, qui demande au serveur ce
// qu'il y a à dire. Ce fichier ne met rien en cache et n'intercepte aucune page.
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => e.waitUntil(self.clients.claim()));

self.addEventListener('push', (e) => {
  e.waitUntil(
    (async () => {
      // Le jeu est à l'écran : il montre déjà tout.
      const pages = await self.clients.matchAll({ type: 'window' });
      if (pages.some((p) => p.visibilityState === 'visible')) return;
      let alertes = [];
      try {
        const reponse = await fetch('/api/alertes', { credentials: 'same-origin' });
        if (reponse.ok) alertes = await reponse.json();
      } catch {
        // Pas de réseau : l'alerte générale ci-dessous.
      }
      const deja = new Set((await self.registration.getNotifications()).map((n) => n.tag));
      // Le navigateur exige une notification à chaque envoi.
      if (alertes.length === 0) alertes = [{ cle: 'fondation', titre: 'Fondation', texte: 'Il se passe quelque chose à ta base.', chemin: '/' }];
      const neuves = alertes.filter((a) => !deja.has(a.cle));
      for (const a of neuves.length > 0 ? neuves : alertes.slice(-1)) {
        await self.registration.showNotification(a.titre, {
          body: a.texte,
          tag: a.cle,
          lang: 'fr',
          icon: '/icone-192.png',
          data: { chemin: a.chemin },
        });
      }
    })(),
  );
});

self.addEventListener('notificationclick', (e) => {
  e.notification.close();
  const chemin = e.notification.data?.chemin ?? '/';
  e.waitUntil(
    (async () => {
      const [page] = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
      if (!page) return self.clients.openWindow(chemin);
      await page.focus();
      page.postMessage({ alerte: chemin });
    })(),
  );
});
