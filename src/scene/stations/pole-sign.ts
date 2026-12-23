import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'
import type {Site} from './house-parts.ts'

// The tall name pole at the edge of a station square, blue or near black by
// station (photographs 20265, 25056, 25263, 28255, 37230 and 52893). Its spot
// on the square is an estimate. `land` is the ground there above the
// building's own.
const black=['P129','P132','K125','K318']

export function poleSign(b:Batch,st:Platform,s:Site,u:number,v:number,land:number){
  const code=st.stop.code,ink=black.includes(code)?'#2a2f38':'#22509a',key='Pole sign '+code
  if(typeof document!=='undefined'&&!b.kit.has(key))b.kit.sign(key,canvasMap(128,520,(g,w,h)=>{
    g.fillStyle=ink;g.fillRect(0,0,w,h)
    g.fillStyle='#fff';g.textAlign='center';g.textBaseline='middle'
    const name=[...st.stop.name+'역'],step=Math.min(98,400/name.length)
    name.forEach((c,i)=>{
      g.font=`700 ${Math.min(88,step*.95)}px `+stationFont(false,c)
      g.fillText(c,w/2,26+step*(i+.5),w-16)
    })
    const y=26+step*name.length+22
    g.font='600 19px '+stationFont(false,st.stop.en)
    g.fillText(st.stop.en,w/2,y,w-14);g.fillText('Station',w/2,y+24,w-14)
  }))
  b.ownSign(key)
  s.box('base',u,v,land+.55,1.5,.5,1.7,0x8d9194)
  s.box('paint',u,v,land+4.2,1.42,.36,5.6,parseInt(ink.slice(1),16))
  s.sign(key,u,v+.19,land+4.2,1.36,5.52)
  s.sign(key,u,v-.19,land+4.2,1.36,5.52,true)
}
