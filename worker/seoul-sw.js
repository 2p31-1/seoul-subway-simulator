// Generated with a versioned home screen and its exact hashed entry points.
const base=new URL(self.registration.scope).pathname
// Cache Storage is shared across all GitHub Pages projects on the origin.
const prefix=base==='/'?'seoul-sim-':'seoul-sim:'+base+':'
const version=prefix+'__REVISION__'
const core=__CORE__
self.addEventListener('install',event=>{
  event.waitUntil(caches.open(version).then(cache=>cache.addAll(core.map(path=>new Request(path,{cache:'reload'})))))
})
self.addEventListener('activate',event=>{
  event.waitUntil((async()=>{
    for(const key of await caches.keys()){
      if(key.startsWith(prefix)&&key!==version)await caches.delete(key)
    }
    await self.clients.claim()
  })())
})
self.addEventListener('fetch',event=>{
  const request=event.request
  const url=new URL(request.url)
  if(request.method!=='GET'||url.origin!==self.location.origin||request.headers.has('range'))return
  if(!url.pathname.startsWith(base))return
  const path=url.pathname.slice(base.length)
  const home=request.mode==='navigate'&&(path===''||path==='index.html')
  // Do not intercept live feeds, non-Seoul pages or other navigations.
  if(!home&&(request.mode==='navigate'||path!=='seoul.webmanifest'&&!/^(assets|art\/seoul|data|materials|wasm|audio|icons)\//.test(path)))return
  event.respondWith((async()=>{
    const cache=await caches.open(version)
    const key=home?base:request
    const cached=await cache.match(key)
    if(cached)return cached
    const response=await fetch(request)
    if(response.ok&&response.status===200&&!response.redirected&&!response.headers.get('Cache-Control')?.includes('no-store')){
      // Only fetch scenery as it is used. Full storage must not block play.
      try{await cache.put(key,response.clone())}catch{}
    }
    return response
  })())
})
