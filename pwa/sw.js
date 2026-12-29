// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

// Strict Offline Cache-First Service Worker — Zero Cloud Telemetry, Zero External Origins
const CACHE_NAME = "tupa-offline-science-pwa-v1";
const CORE_ASSETS = [
  "./",
  "./index.html",
  "./manifest.webmanifest",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then(async (cache) => {
      await cache.addAll(CORE_ASSETS);
      try {
        const wasmResp = await fetch("./tupa_epistemic_verifier.wasm");
        if (wasmResp && wasmResp.ok) {
          await cache.put("./tupa_epistemic_verifier.wasm", wasmResp);
        }
      } catch (_) {
        // Optional companion WASM file when hosted offline without pre-compiled binary
      }
    })
  );
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(
        keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k))
      )
    )
  );
  self.clients.claim();
});

self.addEventListener("fetch", (event) => {
  const url = new URL(event.request.url);
  if (url.origin !== self.location.origin) {
    event.respondWith(new Response("Blocked external origin by Lx8 Zero-Cloud Covenant", { status: 403 }));
    return;
  }
  event.respondWith(
    caches.match(event.request).then((cached) => cached || fetch(event.request))
  );
});
