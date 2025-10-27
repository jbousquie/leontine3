const CACHE_NAME = 'leontine-cache-v1';
const urlsToCache = [
    '/',
    '/index.html',
    '/style.css',
    '/reactive.css',
    '/manifest.json',
    '/leontine3.js',
    '/leontine3_bg.wasm'
];

self.addEventListener('install', event => {
    event.waitUntil(
        caches.open(CACHE_NAME)
            .then(cache => {
                console.log('Opened cache');
                return cache.addAll(urlsToCache);
            })
    );
});

self.addEventListener('fetch', event => {
    event.respondWith(
        caches.match(event.request)
            .then(response => {
                if (response) {
                    return response;
                }
                return fetch(event.request);
            })
    );
});
