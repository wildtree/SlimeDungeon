// ゲームのファイルを手元に控えて、オフラインでも動くようにする。
// 中身が変わると版の印が変わり、新しい版として入る。画面の「更新する」が押されるまでは切り替えない。
// (アットマークで囲んだところは web/build.py が埋める)
const PREFIX = "slimedungeon2:" + self.registration.scope + ":", CACHE = PREFIX + "@BUILD@", FILES = @FILES@;
self.addEventListener("install", e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.map(f => new Request(f, { cache: "reload" }))))));
self.addEventListener("activate", e => e.waitUntil((async () => {
  for (const k of await caches.keys()) if (k.startsWith(PREFIX) && k !== CACHE) await caches.delete(k);
  await self.clients.claim();
})()));
self.addEventListener("message", e => { if (e.data === "activate") self.skipWaiting(); });
self.addEventListener("fetch", e => {
  if (e.request.method !== "GET" || !e.request.url.startsWith(self.registration.scope)) return;
  e.respondWith(caches.open(CACHE).then(c => c.match(e.request, { ignoreSearch: true })).then(r => r || fetch(e.request)));
});
