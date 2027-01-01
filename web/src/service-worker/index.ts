import { version } from '$app/env';
import { assets, immutable, prerendered } from '$app/manifest';
import { resolve } from '$app/paths';
import { self } from '$app/service-worker';

// Everything the game needs, fetched once at install; after that it never needs
// the network. Each release gets its own cache.
const CACHE = `am-domino-${version}`;
const FILES = [...immutable, ...assets, ...prerendered].map(({ path }) => resolve(path));

self.addEventListener('install', (event) => {
	// Past the browser's own cache, which may still hold the previous release.
	const fresh = FILES.map((file) => new Request(file, { cache: 'reload' }));
	event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(fresh)));
	// Takes over at once; +layout.svelte then reloads the page.
	self.skipWaiting();
});

self.addEventListener('activate', (event) => {
	event.waitUntil(
		caches
			.keys()
			.then((keys) => keys.filter((key) => key !== CACHE && key.startsWith('am-domino-')))
			.then((old) => Promise.all(old.map((key) => caches.delete(key))))
	);
});

self.addEventListener('fetch', (event) => {
	const { request } = event;
	if (request.method !== 'GET' || new URL(request.url).origin !== self.location.origin) return;
	event.respondWith(
		caches
			.open(CACHE)
			.then((cache) => cache.match(request, { ignoreSearch: true }))
			.then((cached) => cached ?? fetch(request))
	);
});
