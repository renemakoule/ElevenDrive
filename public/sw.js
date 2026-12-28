// ElevenDrive Service Worker - Notifications Push Système en arrière-plan (même app fermée)
self.addEventListener("install", () => {
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(self.clients.claim());
});

self.addEventListener("push", (event) => {
  let payload = {
    title: "ElevenDrive",
    body: "Nouvelle notification disponible.",
    type: "info",
    module: "systeme",
    id: "",
  };

  if (event.data) {
    try {
      const parsed = event.data.json();
      payload = { ...payload, ...parsed };
    } catch {
      payload.body = event.data.text() || payload.body;
    }
  }

  const options = {
    body: payload.body,
    icon: "/app-icon.png",
    badge: "/app-icon.png",
    silent: false, // Déclenche la sonnerie système native de l'appareil
    vibrate: [200, 100, 200],
    tag: payload.id || payload.module || "elevendrive-notif",
    renotify: true,
    requireInteraction: payload.type === "critical",
    data: payload,
  };

  event.waitUntil(self.registration.showNotification(payload.title, options));
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((clientList) => {
      for (const client of clientList) {
        if ("focus" in client) {
          return client.focus();
        }
      }
      if (self.clients.openWindow) {
        return self.clients.openWindow("/");
      }
    }),
  );
});
