// Keep the same SI calculations available in headless tools and in browsers
// where WebAssembly is disabled by the host's content security policy.
export const fallback={
  traction:(speed:number,rating:number)=>rating/3.6*Math.min(1,11/(speed||1)),
  resistance:(speed:number)=>.014+.000086*speed*speed,
  rolling:(speed:number,grade:number)=>-fallback.resistance(speed)-grade*9.806,
  acceleration(speed:number,grade:number,accel:number,brake:number,notch:number):number{
    const force=notch>0?fallback.traction(speed,accel)*notch/5:notch===-9?-1.31:notch*(brake/3.6)/8
    return force+fallback.rolling(speed,grade)
  },
  slew:(current:number,target:number,dt:number,jerk:number)=>current+Math.max(-jerk*dt,Math.min(jerk*dt,target-current)),
  velocity:(speed:number,accel:number,dt:number,limit:number)=>Math.max(0,Math.min(limit,speed+accel*dt)),
  travel:(start:number,end:number,dt:number)=>(start+end)*.5*dt
}
export let dynamics=fallback
let ready:Promise<'wasm'|'js'>|undefined
export function loadDynamics(bytes?:Uint8Array){
  return ready??=(async()=>{
    try{
      let data:ArrayBuffer
      if(bytes)data=Uint8Array.from(bytes).buffer
      else{
        const file=await fetch('./wasm/rail_core.wasm',{signal:AbortSignal.timeout(8000)})
        if(!file.ok)throw new Error('rail_core.wasm '+file.status)
        data=await file.arrayBuffer()
      }
      const {instance}=await WebAssembly.instantiate(data)
      for(const fn of Object.keys(fallback)){
        if(typeof instance.exports[fn]!=='function')throw new Error('Missing rail_core export '+fn)
      }
      dynamics=instance.exports as unknown as typeof fallback
      return 'wasm' as const
    }catch(error){
      console.warn('WebAssembly unavailable, using JavaScript dynamics',error)
      return 'js' as const
    }
  })()
}
