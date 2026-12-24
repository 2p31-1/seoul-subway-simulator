import {random} from '../geometry.ts'
import {pine} from '../pine.ts'
import {court,paving} from './arex-unseo-plaza.ts'
import {type Shed} from './arex-parts.ts'
import {ground,mass,spot} from './arex-hall-parts.ts'

// Block paving around the ways in: grey at Long-term Parking and Government
// Complex (photos 44116, 44119, 44082), tan with dark red bands at Paradise
// City, where it runs on under the hall (43805, 43808, 43811), and tan at Water
// Park and Yongyu (43237, 44044). The extents are estimates.
const grey={tones:['#a59f97','#9a948c','#b1aaa1','#8e8983'],joint:'#7f7a74',plain:0xa09a92}
const tan={tones:['#b39a7c','#a98e70','#bda68a','#9c8265'],joint:'#85705a',plain:0xac9376}
const pale={tones:['#b3a28f','#a89582','#c0b09d','#9c8a78'],joint:'#887868',plain:0xb09f8c}
const kinds:Record<string,typeof grey>={'102':grey,'103':grey,'104':tan,'105':tan,'106':pale}
const red=0x8c4a40

function blocks(s:Shed){
  const code=s.st.stop.code,kind=kinds[code]??grey
  const key=paving(s,kind===tan?'Maglev tan blocks':kind===pale?'Maglev pale blocks':'Maglev grey blocks',.25,kind.tones,kind.joint)
  return {key,color:key==='cement'?kind.plain:0xffffff}
}
/** Paving round one way in, from the end of the hall wall to past the porch. */
export function exitCourt(s:Shed,x:(o:number)=>number,top:number,porch:number,out:number){
  const {key,color}=blocks(s),a=porch-5,z=top+2.4,near=x(-out-.2),far=x(s.st.stop.code==='104'?9.1:7.9)
  court(s,key,a,z,near,far,.05,color,ground)
  if(s.st.stop.code==='104')for(const t of [a+1,porch-1.6])court(s,'cement',t,t+.9,near,far,.062,red,ground)
}
/** Paving below the hall of Paradise City, and young pines at Water Park. */
export function maglevGround(s:Shed,q:(k:number,o:number)=>number,w:number,from:number,to:number){
  const code=s.st.stop.code
  if(code==='104'){
    const {key,color}=blocks(s)
    court(s,key,from,to,q(-1,w+.3),q(1,w+.3),.05,color,ground)
    for(let t=from+8;t<to-2;t+=12){
      court(s,'cement',t,t+1.5,q(-1,w-4),q(1,w-4),.062,red,ground)
      court(s,'cement',t+2.2,t+2.45,q(-1,w+.3),q(1,w+.3),.062,0x5d5a57,ground)
    }
    // Two plain benches face each other: photo 43808.
    for(const k of [-1,1]){
      const t=from+20,o=q(k,2.6),y=ground(s,t,o)
      mass(s,'base',t,o,y+.45,.42,.06,1.5,0x4a3b30)
      for(const e of [-.6,.6])mass(s,'steel',t+e,o,y+.22,.38,.44,.05,0x2e3133)
    }
  }
  if(code==='105'){
    const rng=random(1053)
    for(const k of [-1,1])for(let i=0;i<5;i++){
      const t=to-4-i*4.6-rng()*1.5,o=q(k,w+5.2+rng()*2),p=spot(s,[t,o,ground(s,t,o)])
      pine(s.b,p.x,p.y,p.z,2.1+rng()*1.3,rng)
    }
  }
}
