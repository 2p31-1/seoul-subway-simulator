import type {Batch,ProfilePoint} from '../geometry.ts'
import type {Course,Platform} from '../../course.ts'
import {bankSurface,railFoot} from '../rail-ground.ts'
import {gapAt} from '../way.ts'

// Pungsan lies in a cutting between two walls of split stone, with a strip of
// empty track bed between each platform and its wall. Photographs are listed
// in docs/seoul-station-survey.md. The height is read off the canopy, the
// ends of the walls follow the terrain model.
const station=(c:Course)=>/^KcS?$/.test(c.line.code)?c.stations?.find(s=>s.stop.code==='K325'):undefined
export const pungsan=(c:Course,st:Platform)=>/^KcS?$/.test(c.line.code)&&st.stop.code==='K325'

// Top of the wall above the rail, by distance towards Baengma from the stop.
const crest:[number,number][]=[[-400,.5],[-300,2.4],[-170,4.6],[-90,6.3],[90,6.3],[180,4.8],[300,2.6],[400,.5]]
export function stoneTop(u:number){
  if(u<=crest[0][0]||u>=crest.at(-1)![0])return .5
  const i=crest.findIndex(([q])=>u<=q),[p,h]=crest[i-1],[q,y]=crest[i]
  return h+(y-h)*(u-p)/(q-p)
}
/** Reach of the terrain cut beside the walls, instead of a broad valley.
 *  Sinchon on the branch to Seoul Station has its own tiled walls. */
export function stoneCut(c:Course,d:number):[number,number]|undefined{
  const st=station(c),sinchon=c.line.code==='KcS'?c.stations?.find(s=>s.stop.code==='P314'):undefined
  if(sinchon&&Math.abs(d-sinchon.d)<sinchon.half+20)return [34,84]
  return st&&Math.abs(d-st.d)<400?[34,84]:undefined
}

// Pale grey blocks, weathered darker along the joints (#352, #36817, #46864).
const stone=0xc6c5bf,joint=0x9c9b95,relief=0xcfcdc6,cut=0x96948e
// Outlines on the panels, metres from their centre.
type Line=readonly (readonly [number,number])[]
const carvings:readonly (readonly Line[])[]=[
  // Two cranes in flight over a strip of cloud.
  [[[-1.7,.1],[-1.25,.16],[-.95,.42],[-.7,.12],[-.3,.2],[-.75,-.02],[-1.25,.02],[-1.7,.1]],[[.2,-.1],[.65,-.02],[.9,.34],[1.15,-.02],[1.6,.1],[1.1,-.2],[.65,-.18],[.2,-.1]],[[-1.8,-.5],[-1.3,-.42],[-.7,-.52],[0,-.44]]],
  // A crane standing in the reeds.
  [[[-.5,-.6],[-.45,-.15],[-.75,.05],[-.3,.2],[.1,.02],[-.2,-.12],[-.45,-.15]],[[-.3,.2],[-.12,.5],[.12,.55]],[[.7,-.65],[.85,0],[1.05,.45]],[[1,-.65],[1.05,-.1],[1.35,.3]],[[1.3,-.65],[1.3,-.2],[1.65,.05]],[[-1.8,-.62],[1.85,-.62]]],
  // Hills above the water.
  [[[-1.9,-.2],[-1.3,.35],[-.8,.02],[-.2,.55],[.5,-.05],[1,.28],[1.8,-.2]],[[-1.7,-.42],[-.9,-.36],[-.2,-.44]],[[.1,-.56],[.8,-.5],[1.7,-.58]]]
]
export function stoneWalls(b:Batch,st:Platform,lo:number,hi:number){
  const c=b.course,dir=c.dir,gap=gapAt(c,st.d)
  const top=(d:number)=>stoneTop((d-st.d)*dir)
  const from=st.d-398,to=st.d+398
  for(const s of [-1,1]){
    // Clear of the platform by the width of the lifted track.
    const reach=(s<0?-lo:hi-gap)+4.7
    const axis=(d:number)=>s<0?-reach:gapAt(c,d)+reach
    const side=(points:ProfilePoint[])=>s>0?points:points.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse()
    const lift=(d:number,_:number,y:number)=>y===99?top(d):y===98?top(d)-.5:y
    b.sweep('base',from,to,side([[-.35,-1.4],[0,99],[.45,99],[.45,98]]),stone,2.6,8,axis,undefined,false,undefined,0,lift)
    // Courses of split blocks, on the slight batter of the face. The upright
    // joints are drawn beside the platforms only.
    const flush=(d:number,h:number)=>axis(d)-s*(.37-.35*(h+1.4)/(top(d)+1.4))
    for(let k=0,y=-.4;y<6.2;y+=.42,k++){
      const h=(d:number)=>Math.min(y,top(d)-.08)
      b.sweep('paint',from,to,side([[0,0],[0,.035]]),joint,2,14,d=>flush(d,h(d)),undefined,false,undefined,0,(d,_,v)=>h(d)+v)
      if(y<0||y>5.6)continue
      for(let d=st.d-st.half+(k%2)*.6;d<st.d+st.half;d+=1.2){
        const x=flush(d,y),q=flush(d,y+.42)
        b.quad('paint',b.coord(d-.015,x,y),b.coord(d+.015,x,y),b.coord(d+.015,q,y+.42),b.coord(d-.015,q,y+.42),joint)
      }
    }
    // Smooth panels with cranes, reeds and hills cut into them.
    for(let k=0;k<19;k++){
      const d=st.d+dir*(-81+9*k),x=axis(d)-s*.2
      b.box('base',d,x,3.25,.12,1.55,4.1,relief)
      for(const line of carvings[k%carvings.length])for(let i=1;i<line.length;i++){
        const [[o,y],[u,v]]=[line[i-1],line[i]],l=Math.hypot(u-o,v-y),n=-(v-y)/l*.018,m=(u-o)/l*.018,z=x-s*.065
        b.quad('paint',b.coord(d+o-n,z,3.25+y-m),b.coord(d+u-n,z,3.25+v-m),b.coord(d+u+n,z,3.25+v+m),b.coord(d+o+n,z,3.25+y+m),cut)
      }
    }
    // Grey downpipes.
    for(let u=-67.5;u<=67.5;u+=27)b.box('base',st.d+dir*u,axis(st.d+dir*u)-s*.24,2.6,.22,7,.34,0x9aa9b4)
    // Cable pipes along the foot, rail on the coping and grass above.
    for(const y of [.05,.3])b.sweep('steel',from,to,side([[-.62,y],[-.62,y+.12],[-.5,y+.12]]),0xa7a9a5,2,8,axis)
    for(const y of [.55,1.05])b.sweep('steel',from,to,side([[.2,y],[.2,y+.05],[.25,y+.05]]),0x8f9896,2,8,axis,undefined,false,undefined,0,(d,_,v)=>top(d)+v)
    for(let d=from+1.6;d<to;d+=3.2)b.box('steel',d,axis(d)+s*.22,top(d)+.53,.05,1.08,.05,0x8f9896)
    b.sweep(bankSurface(b),from,to,side([[.45,1],[5,1],[40,0]]),0xffffff,23,8,axis,undefined,false,undefined,0,
      (d,x,y)=>y===1?top(d)-.42:Math.min(top(d)-.42,railFoot(c,d,axis(d)+x,top(d)-1.3)+.85))
    // Grass has taken the bed of the lifted track.
    b.sweep(bankSurface(b),st.d-st.half-4,st.d+st.half+4,side([[-4.65,-.72],[-2.4,-.55],[-.3,-.66]]),0xe9e2c8,9,8,axis)
  }
}
