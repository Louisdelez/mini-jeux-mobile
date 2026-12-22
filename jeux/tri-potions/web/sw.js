// Service worker : le jeu fonctionne hors ligne une fois installé.
// VERSION est mise à jour automatiquement par build.sh à chaque compilation.
const VERSION = '20261222-115511';
const CACHE = `tri-potions-${VERSION}`;
const FICHIERS = [
  './',
  './index.html',
  './demarrage.js',
  './style.css',
  './manifest.webmanifest',
  './pkg/tri_potions.js',
  './pkg/tri_potions_bg.wasm',
  './icones/icone-192.png',
  './icones/icone-512.png',
  './icones/apple-touch-icon.png',
];

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(FICHIERS)).then(() => self.skipWaiting()));
});

// Seuls les anciens caches de ce jeu sont effacés : d'autres applications (le Hub mobile, les
// autres jeux) peuvent vivre sur la même adresse.
self.addEventListener('activate', (e) => {
  e.waitUntil(
    caches.keys()
      .then((cles) => Promise.all(cles.filter((k) => k.startsWith('tri-potions-') && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

// Réseau d'abord (pour recevoir les mises à jour), cache si hors ligne.
self.addEventListener('fetch', (e) => {
  if (e.request.method !== 'GET') return;
  e.respondWith(
    fetch(e.request, { cache: 'no-cache' }) // revérifie auprès du serveur : pas de page périmée
      .then((rep) => {
        if (rep.ok && new URL(e.request.url).origin === location.origin) {
          const copie = rep.clone();
          caches.open(CACHE).then((c) => c.put(e.request, copie));
        }
        return rep;
      })
      .catch(() => caches.match(e.request, { ignoreSearch: true }))
  );
});
