import type {HandleLayout} from '../train/handle-layout.ts'

export type NotchAction='power'|'brake'|'masterUp'|'masterDown'|'center'|'releaseBrake'|'applyBrake'
export const notchKeys:Partial<Record<string,NotchAction>>={
  KeyQ:'masterDown',KeyA:'center',KeyZ:'masterUp',
  Comma:'releaseBrake',Period:'applyBrake',KeyW:'power',KeyS:'brake'
}

// W/S and the large touch controls always span both ranges. On a two-handle
// desk the master stops at coast and a brake application drops traction.
// Reserve emergency for B or slash, including when holding at full service.
export function nextNotch(n:number,action:NotchAction,layout:HandleLayout){
  switch(action){
    case 'center':return n-Math.sign(n)
    case 'releaseBrake':return n<0?n+1:n
    case 'applyBrake':return n<=-8?n:Math.min(n,0)-1
    case 'masterDown':if(layout==='twin')return n>0?n-1:n
      return n<=-8?n:n-1
    case 'masterUp':if(layout==='twin'&&n<0)return n
      return Math.min(5,n+1)
    case 'power':return Math.min(5,n+1)
    case 'brake':return n<=-8?n:n-1
  }
}

// One repeat owner across keyboard and pointer. Letting go of an older
// key must not cancel a newer hold. Timing is independent of OS key repeat,
// frame rate, and the simulated clock multiplier.
export class NotchHold {
  private owner?:string
  private timer?:ReturnType<typeof setTimeout>
  press(key:string,step:()=>void){
    if(this.owner===key)return
    this.release()
    this.owner=key
    const tick=(delay:number)=>{
      step()
      if(this.owner===key)this.timer=setTimeout(()=>tick(135),delay)
    }
    tick(310)
  }
  release(key?:string){
    if(key!==undefined&&key!==this.owner)return
    clearTimeout(this.timer)
    this.owner=undefined
    this.timer=undefined
  }
}
