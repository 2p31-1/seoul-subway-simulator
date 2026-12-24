import {test} from 'node:test'
import assert from 'node:assert/strict'
import {gwanggyoRib} from '../src/scene/stations/gwanggyo.ts'

test('Gwanggyo ribs rise by the windows, join end to end and leave the aisle free',()=>{
  for(const side of [-1,1]){
    const parts=[]
    gwanggyoRib({box:(...a)=>parts.push(a)},10,-9,13,side,1.1,[side<0?-6:10],0xa2a2a1)
    const ribs=parts.filter(p=>p[0]==='paint'),wall=side<0?-9:13
    let last
    for(const [,,x,y,,h,,,,,turn] of ribs){
      const ux=-Math.sin(turn)*h/2,uy=Math.cos(turn)*h/2
      if(last)assert(Math.hypot(x-ux-last[0],y-uy-last[1])<.08)
      last=[x+ux,y+uy]
      for(const s of [-1,1])if(y+s*uy<3.8)assert(Math.abs(x+s*ux-wall)<.5)
    }
    // The top follows the roof 5.95 m to 8.63 m above the rail.
    const t=2*(last[0]+9)/22-1
    assert(Math.abs(last[1]-(5.95+2.68*(1-t*t)))<.2)
  }
})
