// Injected at document start by the debug executable only. Use the same
// controls as a player, without access to Game or Simulation internals.
(() => {
  const send = (type, text) => webkit.messageHandlers.probe.postMessage({type, text: String(text)})
  const $ = selector => document.querySelector(selector)
  const key = (code, key) => {
    for (const event of ['keydown', 'keyup']) {
      window.dispatchEvent(new KeyboardEvent(event, {key, code, bubbles:true, cancelable:true}))
    }
  }
  const log = (...values) => send('log', values.join(' '))
  addEventListener('error', e => send('fail', e.message || e.error))
  addEventListener('unhandledrejection', e => send('fail', e.reason))
  // WKWebView suspends animation callbacks on an occluded desktop. Only
  // the injected debug probe can drive a hidden window from wall time.
  // Keep native frame IDs so a cancellation retires both callbacks.
  const request=window.requestAnimationFrame.bind(window)
  const cancel=window.cancelAnimationFrame.bind(window)
  const timers=new Map()
  let reported=false
  window.cancelAnimationFrame=id=>{
    clearTimeout(timers.get(id))
    timers.delete(id)
    cancel(id)
  }
  window.requestAnimationFrame=callback=>{
    if(!document.hidden)return request(callback)
    const id=request(t=>{
      if(!timers.has(id))return
      clearTimeout(timers.get(id))
      timers.delete(id)
      callback(t)
    })
    timers.set(id,setTimeout(()=>{
      window.cancelAnimationFrame(id)
      if(!reported)log('FRAME','hidden WebKit, using timed frames')
      reported=true
      callback(performance.now())
    },50))
    return id
  }
  const report = console.error
  console.error = (...args) => {
    report.apply(console, args)
    send('fail', args.map(String).join(' ').slice(0,1800))
  }
  localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'day', weather:'clear', quality:'low', muted:true}))
  const started = performance.now()
  let checked=!new URLSearchParams(location.search).has('wasm')
  if (!checked) {
    fetch('./wasm/rail_core.wasm').then(async response=>{
      const type=response.headers.get('Content-Type')
      if (!response.ok || type!=='application/wasm') throw Error('Unexpected WASM response '+type)
      await WebAssembly.compileStreaming(response)
      log('WASM', type)
      checked=true
    })
  }
  let lastLoad='', nextReport=0
  let state='map', before='', speed=0
  const timer=setInterval(() => {
    if (state==='map' && checked && $('#drive') && $('#s-map')?.width) {
      const station = $('#station').selectedOptions[0]?.textContent
      if (!station?.includes('서빙고')) return send('fail','Wrong station '+station)
      send('menu','MAP '+station+', '+$('#route').selectedOptions[0]?.textContent)
      state='load'
    } else if (state==='load' && $('#loading')?.hidden && !$('#game')?.hidden && $('#watch')?.textContent) {
      if (new URLSearchParams(location.search).has('wasm') && $('#game').dataset.dynamics!=='wasm')
        return send('fail','Game did not select WASM dynamics')
      const canvas=$('#view'), gl=canvas?.getContext('webgl2')
      if (!gl || gl.isContextLost() || canvas.width<320 || canvas.height<200) return send('fail','No WebGL 2 frame')
      canvas.addEventListener('webglcontextlost', () => send('fail','WebGL context lost'))
      log('CAB',gl.getParameter(gl.VERSION), gl.getParameter(gl.RENDERER),canvas.width+'x'+canvas.height)
      nextReport=performance.now()+12000
      before=$('#watch').textContent
      if (Number($('#kmh').textContent)!==0) return send('fail','Expected stationary start')
      key('Space',' ')
      state='depart'
    } else if (state==='load' && $('#loading span')?.textContent!==lastLoad) {
      lastLoad=$('#loading span')?.textContent
      log('LOAD', lastLoad)
    } else if (state==='depart') {
      const kmh=Number($('#kmh').textContent)
      if (performance.now()>nextReport) {
        log('DEPART',document.visibilityState,$('#watch').textContent,$('#notch').textContent,
          $('#state-pill').textContent,$('#pause-layer').hidden?'running':'paused')
        nextReport=performance.now()+15000
      }
      key('KeyW','w')
      if (kmh>=8 && kmh>speed && $('#watch').textContent!==before) {
        clearInterval(timer)
        if (!$('#next-name').textContent.includes('한남')) return send('fail','Unexpected destination')
        send('pass','DRIVE 0 → '+kmh+' km/h, '+$('#notch').textContent+', '+before+' → '+
          $('#watch').textContent+', next '+$('#next-name').textContent+
          ' ('+Math.round((performance.now()-started)/1000)+'s elapsed)')
      }
      speed=kmh
    }
  }, 350)
  setTimeout(() => send('fail','Timeout at '+state+' '+document.body.innerText.slice(0,360)), 180000)
})()
