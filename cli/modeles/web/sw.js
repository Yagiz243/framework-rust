// Reçoit les notifications, même quand la page est fermée.
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', e => e.waitUntil(self.clients.claim()));

self.addEventListener('push', e => {
  let m = {};
  try { m = e.data.json(); } catch {}
  const title = m.title || 'Nouveau message';
  e.waitUntil(Promise.all([
    self.registration.showNotification(title, { body: m.body || '', tag: m.tag, renotify: !!m.tag, icon: 'icon.png' }),
    m.badge ? self.navigator.setAppBadge?.(m.badge)?.catch(() => {}) : null,
  ]));
});

self.addEventListener('notificationclick', e => {
  e.notification.close();
  e.waitUntil(self.clients.matchAll({ type: 'window', includeUncontrolled: true })
    .then(pages => pages[0] ? pages[0].focus() : self.clients.openWindow('./')));
});
