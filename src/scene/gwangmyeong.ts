import {stationSurvey,type Survey} from './station-survey.ts'
import {HALF,PI,type Batch} from './geometry.ts'
import {canvasMap} from './materials.ts'
import {railCentre} from './turnout.ts'
import type {Platform} from '../course.ts'
import type {signs} from './signs.ts'
import type {Apron} from './openStation.ts'

// OSM ways 167713999, 167719091, 168404940 and 168405060. The shuttle
// stop_position nodes are 121.6 m apart along the line. Both fall on the
// outside roads, with the KTX islands and the two through roads in between.
// Fixed east-to-west order: 5, 2, 4, through pair, 3, 1, 6.
const axes=[0,3.8,21.4,27.1,32.4,39.6,58,61.7]
export function gwangmyeongLayout(d:number,dir:number){
  const center=d+(dir===1?-65:-56.6)
  const tracks=axes.map(x=>dir===1?x:61.7-x)
  return {center,tracks,start:center-222.5,end:center+222.5}
}

type Layout=ReturnType<typeof gwangmyeongLayout>
type Signs=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void
const white=0xdce0df,green=0x378a7c,navy=0x1e477a

function trackHall(b:Batch,{start,end,center,tracks}:Layout){
  const gauge=railCentre(1.435)
  b.sweep('cement',start,end,[[-14,-.47],[76,-.47]],0x74767a,2.8)
  // The outer two running tracks continue through the ordinary way batches.
  for(const x of tracks.slice(1,7)){
    b.sweep('stone',start,end,[[x-1.79,-.38],[x-1.32,-.261],[x+1.32,-.261],[x+1.79,-.38]],0x89888a,1.4)
    const near=x<5
    for(let d=start+.3;d<end;d+=.625){
      b.box('sleeper',d,x,-.212,2.47,.124,.248,0x888580)
      if(near)for(const q of [x-gauge,x+gauge]){
        b.box('rubber',d,q,-.147,.302,.024,.187,0x312f2e)
        for(const s of [-1,1])b.box('grime',d,q+s*.093,-.112,.047,.053,.112,0x875f42)
      }
    }
    for(const q of [x-gauge,x+gauge]){
      b.sweep('grime',start,end,[[q-.064,-.15],[q-.013,-.11],[q-.013,-.02],[q+.013,-.02],[q+.013,-.11],[q+.064,-.15]],0x80503a)
      b.sweep('chrome',start,end,[[q-.0335,-.024],[q-.032,0],[q+.032,0],[q+.0335,-.024]],0xd8d7cf)
    }
  }
  // The through pair is isolated from the platform roads by concrete
  // parapets capped with blue acoustic panels.
  for(const i of [2,4]){
    const x=(tracks[i]+tracks[i+1])/2
    b.sweep('cement',start,end,[[x-.16,-.47],[x-.16,1.62],[x+.16,1.62],[x+.16,-.47]],0x96958b,2)
    b.sweep('paint',start,end,[[x-.085,1.62],[x-.085,2.15],[x+.085,2.15],[x+.085,1.62]],navy)
    for(let d=start;d<end;d+=4.2)b.box('steel',d,x,1.895,.2,.57,.074,0x969698)
  }
  hallWires(b,{start,end,center,tracks})
}

export function hallWires(b:Batch,{start,end,center,tracks}:Layout){
  // Twin cantilevers spring from the island edges and the centre barriers.
  const shuttle=(x:number)=>x===tracks[0]||x===tracks[7]
  const height=(x:number)=>shuttle(x)?b.course.line.train.wire:5.08
  for(const x of tracks){
    const h=height(x)
    // The outer commuter roads meet the banked approach wire at both
    // ends. The six intercity roads retain their higher contact line.
    b.sweep('steel',start,end,[[-.013,h+.021],[0,h],[.013,h+.021]],0x564c45,1,2,()=>x,undefined,shuttle(x))
    b.sweep('steel',start,end,[[x-.013,6.18],[x,6.201],[x+.013,6.18]],0x564c45)
    for(let j=-37;j<=37;j++){
      const d=center+j*6,roll=shuttle(x)?b.frame(d).roll*b.course.layoutSign(d):0
      b.rod('steel',b.coord(d,x-h*Math.sin(roll),h*Math.cos(roll)+.011),b.coord(d,x,6.19),.007,0x575854)
    }
  }
  for(let i=0;i<8;i+=2){
    const x=tracks[i],y=tracks[i+1],side=Math.sign(y-x)
    const q=i===0?y+side*3.39:i===6?x-side*3.39:(x+y)/2
    for(let j=-7;j<=7;j++){
      const d=center+j*30
      b.pole('base',d,q,3.25,.105,6.94,0x919495)
      for(const a of [x,y]){
        b.rod('steel',b.coord(d,q,6.48),b.coord(d,a,6.48),.054,0x858483,.095)
        const h=height(a),roll=shuttle(a)?b.frame(d).roll*b.course.layoutSign(d):0
        b.rod('steel',b.coord(d,q,5.9),b.coord(d,a-h*Math.sin(roll),h*Math.cos(roll)+.011),.026,0x888688)
        b.box('rubber',d,a,6.345,.11,.32,.115,0x6c5948)
      }
    }
  }
}

// Wayfinding reconstructed from the blue overhead blades in the station
// photographs. Keep these specific to this hall and release them with it.
function blade(b:Batch,n:number){
  const key='gwangmyeong-platform-'+n
  if(typeof document==='undefined')return key
  if(!b.kit.has(key)){
    const text=['','서울 · 용산 방면','부산 · 광주 · 목포 방면','서울 · 용산 방면','부산 · 광주 · 목포 방면','광명행 전철 내리는 곳','영등포행 셔틀전철']
    b.kit.sign(key,canvasMap(640,104,(g,w,h)=>{
      g.fillStyle='#123e7c';g.fillRect(0,0,w,h)
      g.fillStyle='#ffdc52';g.font='bold 82px sans-serif';g.fillText(String(n),24,81)
      g.fillStyle='#fff';g.fillRect(90,10,3,h-20)
      g.font='bold 48px "Apple SD Gothic Neo",sans-serif';g.fillText(text[n],115,70,505)
    }))
  }
  b.ownSign(key)
  return key
}

function platform(b:Batch,hall:Layout,l:number,r:number,h:number,numbers:number[],labels:Signs,bench:Bench,survey:Survey){
  const {start,end,center}=hall
  const shuttle=numbers.length===1
  const x=(l+r)/2
  b.sweep('cement',start,end,[[l,-.46],[l,h-.16],[r,h-.16],[r,-.46]],0xaaa99f,2.3)
  b.sweep('granite',start,end,[[l,h-.17],[l,h],[r,h],[r,h-.17]],shuttle?survey.floor??0xe7e4df:0xe7e4df,2)
  for(const d of [start,end])b.box('cement',d,x,h*.5-.24,r-l,h+.48,.11,0x9f9e98)
  const edges=shuttle?[x<0?1:-1]:[-1,1]
  for(const [i,s] of edges.entries()){
    const edge=s<0?l:r,sign=blade(b,numbers[i])
    const q=edge-s*.52
    b.sweep('bumps',start,end,[[q-.143,h+.013],[q+.143,h+.013]],0xffdf72,.28)
    b.sweep('paint',start,end,[[edge-s*.03,h+.008],[edge-s*.18,h+.008]],0xdedcd6)
    b.sweep('reflection',start,end,[[edge-s*1.4,h+.018],[edge-s*2.8,h+.018]],0xbdd4e4,1.7)
    for(let j=-4;j<=4;j++){
      const d=center+j*44+8
      const a=edge-s*2.48
      b.pole('steel',d,a,h+1.51,.063,3,0x606872)
      b.box('paint',d,a,h+3,3.2,.554,.139,navy)
      for(const k of [-1,1])b.face(sign,d-k*.071,a,h+3,3.14,.512,k===1?0:PI)
    }
  }
  for(let j=-36;j<=36;j++){
    const d=center+j*6
    for(const k of [-1,1])b.box('paint',d,x+k*1.66,h+.005,1.13,.008,1.13,0x838881)
  }
  if(!shuttle)return
  const side=x<0?1:-1
  const wall=side>0?l:r
  b.sweep('tile',start,end,[[wall,h],[wall,7.83]],survey.tile??0xdddcd6,1.6)
  b.sweep('paint',start,end,[[wall+side*.04,h+2.32],[wall+side*.04,h+2.49]],navy)
  for(let j=-5;j<=5;j++){
    const d=center+j*36
    const post=wall+side*.083
    b.box('steel',d,post,h+1.79,.135,.91,4.18,0x545965)
    b.face(labels.nameFor(side<0),d,post+side*.071,h+1.79,4.1,.84,side*HALF)
    if(Math.abs(j)<=2)bench(d+9,wall+side*1.65,side)
    const map=j%2===0,w=map?2.2:1.42
    b.box('paint',d+14,post,h+1.72,.14,1.45,w+.08,0x555859)
    b.face(map?labels.map:labels.ads[Math.abs(j)%4],d+14,post+side*.073,h+1.72,w,1.34,side*HALF)
    if(Math.abs(j)<=3){
      b.pole('steel',d-6,wall+side*1.02,h+.41,.248,.82,0xd3d4d1)
      b.pole('rubber',d-6,wall+side*1.02,h+.823,.192,.016,0x292c32)
    }
  }
}

// Six transverse links, steel stringers and green-tinted glass balustrades.
// Ramp pitch and column bays are estimates from the interior photographs.
function links(b:Batch,center:number,platforms:number[][],labels:Signs,survey:Survey){
  const deck=8.64
  for(const j of [-5,-3,-1,1,3,5]){
    const d=center+j*25
    b.box('cement',d,30.85,deck-.44,90,.88,6.25,0xcccdcb)
    for(const s of [-1,1]){
      const a=d+s*3.13
      const stairs=Math.abs(j)>1&&s===-Math.sign(j)
      const lift=Math.abs(j)===1&&s===1
      const openings=stairs||lift?platforms.map(([l,r])=>(l+r)/2):[]
      const hw=lift?1.62:1.36
      let l=-14
      for(const end of [...openings,75.9+hw]){
        const r=end-hw,w=r-l,x=(l+r)/2
        b.box('glass',a,x,deck+.65,w,1.29,.08,0x54b49e)
        b.box('base',a,x,deck+1.29,w,.089,.09,green)
        b.box('paint',a,x,deck+.94,w,.076,.092,0xf6ce47)
        const count=Math.ceil(w/2.24)
        for(let k=0;k<=count;k++)b.box('base',a,l+w*k/count,deck+.6,.061,1.41,.113,green)
        l=end+hw
      }
      b.box('steel',a,30.85,deck-.48,90,.15,.128,0x8d9494)
    }
    for(const [l,r,h] of platforms){
      const x=(l+r)/2
      for(const side of [-1,1]){
        const q=x+side*2.8
        b.pole('base',d,q,(h+deck)/2,.355,deck-h,h>.57?survey.postColor??white:white)
        b.pole('steel',d,q,h+.162,.399,.324,0xa0a3a4)
      }
      if(Math.abs(j)===1){
        b.box('glass',d+6,x,h+5.45,3.31,10.9,5.75,0x95bdb6)
        for(const a of [-1,1])for(const k of [-1,1])
          b.box('steel',d+6+a*2.83,x+k*1.62,h+5.45,.178,10.9,.172,0x9a9d9d)
        for(const y of [h+.31,h+2.52,deck,deck+2.52])
          b.box('steel',d+6,x,y,3.38,.175,5.77,0x92999b)
        b.box('steel',d+8.89,x,h+1.13,1.72,2.25,.12,0xb2b8b4)
        b.box('rubber',d+8.96,x,h+1.13,.031,2.25,.03,0x424444)
        continue
      }
      const sign=Math.sign(j),foot=d-sign*18.1,top=d-sign*3.15
      const count=46
      for(let k=0;k<count;k++){
        const a=foot+(top-foot)*(k+.5)/count,y=h+(deck-h)*(k+1)/count
        b.box('base',a,x,y-.139,2.69,.276,.346,0x9da1a2)
        b.box('steel',a-sign*.14,x,y,2.68,.018,.043,white)
      }
      for(const s of [-1,1]){
        const q=x+s*1.36
        for(const [y,width,key,color] of [[-.234,.355,'base',white],[.56,.533,'glass',0x5bb3a8],[1.14,.058,'rubber',0x33383c]] as const)
          b.rod(key,b.coord(foot,q,h+y),b.coord(top,q,deck+y),width,color,.133)
      }
      b.box('paint',foot-sign*.78,x,h+2.61,2.87,.596,.12,0x172a3f)
      b.face(labels.exit,foot-sign*.85,x,h+2.61,2.76,.548,sign>0?0:PI)
      for(const k of [-1,1])b.pole('steel',foot-sign*.78,x+k*1.36,h+1.21,.044,2.42,0x536071)
    }
  }
}

// The central barrel vault spans the tracks. The two lower side galleries
// sit over the outside platforms, behind the steel lattice on each side.
// OSM building 371375388, 307 m. Steel and glazing proportions follow
// commons.wikimedia.org/wiki/File:Korail_Gwangmyeong_Station-Interior.JPG
// and File:Two_KTX_trains_and_two_metro_trains_in_Gwangmyeong_Station.JPG.
function atrium(b:Batch,{start,end,center}:Layout){
  const a=center-153.5,z=center+153.5,axis=30.85
  const sky='gwangmyeong-glazing'
  if(typeof document!=='undefined'&&!b.kit.has(sky))b.kit.set(sky,b.kit.material('light').clone())
  const y=(u:number)=>34.8-.00845*u*u
  for(let i=-8;i<8;i++){
    const u=i*5,v=u+5
    const key=Math.abs(u+2.5)<21?sky:'paint'
    b.sweep(key,a,z,[[axis+u,y(u)],[axis+v,y(v)]],key===sky?0xeffaff:0x91999c,1,6)
    b.sweep('base',a,z,[[axis+u-.09,y(u)],[axis+u-.09,y(u)-.43],[axis+u+.09,y(u)-.43]],white,1,6)
    if(key===sky){
      const h=(y(u)+y(v))/2
      b.sweep('base',a,z,[[axis+u+2.5,h],[axis+u+2.5,h-.2],[axis+u+2.6,h-.2]],0xa3a6a4,1,6)
      for(let k=1;k<80;k++)if(k%4)
        b.rod('base',b.coord(a+k*307/80,axis+u,y(u)-.1),b.coord(a+k*307/80,axis+v,y(v)-.1),.059,0x95999b,.109)
    }
  }
  for(let j=-10;j<=10;j++){
    const d=center+j*15.35
    for(let i=-8;i<8;i++){
      const u=i*5,v=u+5
      const p=b.coord(d,axis+u,y(u)-.31),q=b.coord(d,axis+v,y(v)-.31)
      const w=b.coord(d,axis+u+2.5,y(u+2.5)-1.96)
      b.rod('base',p,q,.163,white)
      b.rod('base',b.coord(d,axis+u,y(u)-1.95),b.coord(d,axis+v,y(v)-1.95),.118,white)
      b.rod('base',p,w,.079,white)
      b.rod('base',w,q,.079,white)
    }
    for(const s of [-1,1]){
      // Rows of columns stay behind the escalator handrails. A short
      // corbel carries the arch foot inboard of the lower gallery.
      const q=axis+s*41.65
      b.pole('base',d,q,11.6,.44,22.2,white)
      b.pole('steel',d,q,1.36,.5,.61,0xa2a4a4)
      b.rod('base',b.coord(d,q,17.86),b.coord(d,axis+s*40,y(40)-.14),.234,white)
      for(const t of [-1,1])b.rod('base',b.coord(d,q,13.27),b.coord(d,q+t*3.44,19.81),.25,white)
      b.box('base',d,q-s*1.36,7.34,2.72,.123,.344,0x656e77)
      b.box('strip',d,q-s*1.86,7.22,1.67,.143,.298,0xfffce4)
      if(j<10)for(const t of [-1,1])
        b.rod('base',b.coord(d,q,17.62+t*3.29),b.coord(d+15.35,q,17.62-t*3.29),.126,white)
    }
  }
  for(const s of [-1,1]){
    const q=axis+s*40
    b.sweep('base',a,z,[[q-s*.38,13.3],[q-s*.38,14.2],[q+s*8,14.2],[q+s*8,21.7],[q,21.7]],white,1,6)
    b.sweep('paint',a,z,[[q-s*.396,13.48],[q-s*.396,14.17]],navy,1,6)
    b.sweep('glass',a,z,[[q+s*3,8.51],[q+s*3,13.3]],0xbadae3,1,6)
    b.sweep(sky,a,z,[[q+s*7,8.5],[q+s*7,13.3]],0xa9c6d1,1,6)
    b.sweep('steel',a,z,[[q+s*1.65-.15,17.45],[q+s*1.65+.12,17.69]],0xbbbbbb,1,6)
    for(let d=a;d<=z;d+=4)b.box('base',d,q+s*3,10.94,.25,4.85,.22,white)
    const face=s<0?a:z
    // The platform continues under the low concrete end decks. The curtain
    // wall closes only the space above them, keeping the track mouths open.
    b.box('cement',face+s*(222.5-153.5)/2,axis,8.18,90,1.24,69,0xb6b6af)
    for(let k=-10;k<=10;k++){
      const h=y(k*4)-8.8
      b.box(sky,face+s*.2,axis+k*4,8.8+h/2,4.01,h,.15,0xc2d5dd)
      b.box('base',face,axis+k*4,8.8+h/2,.14,h,.19,0x838d91)
    }
    for(let k=0;k<=12;k++){
      const h=9.5+k*2,w=Math.sqrt((34.8-h)/.00845)
      b.box('base',face,axis,h,Math.min(85,w*2),.115,.183,0x979c9e)
    }
    for(let i=0;i<5;i++){
      const d=face+s*(7+i*13.7)
      b.box('base',d,axis,7.23,90,.66,.77,white)
      for(const x of [-7,12.6,48.8,68.7]){
        b.pole('cement',d,x,4.12,.46,6.64,0xc9c8c1)
        b.box('strip',d,x+2.6,6.89,2.2,.086,.29,0xebe8d8)
      }
    }
  }
  for(const x of [-13.8,75.5]){
    b.sweep('cement',start,end,[[x,-.48],[x,8.76]],0xc1bdb9,2.2)
    b.sweep('strip',start,end,[[x+.16,6.14],[x+.16,6.31]],0xbfc8cf,1,6)
  }
}

function mouths(b:Batch,{start,end,tracks}:Layout){
  const sorted=tracks.toSorted((a,b)=>a-b)
  for(const [d,dir] of [[start,-1],[end,1]]){
    b.box('cement',d,30.85,7.45,90,1.51,.52,0x949692)
    for(let i=0;i<=8;i++){
      const l=i?sorted[i-1]+1.81:-14,r=i<8?sorted[i]-1.81:76
      b.box('cement',d,(l+r)/2,3.13,r-l,7.2,.49,0xa8a59d)
    }
    for(const x of sorted){
      // Keep the player's route open on the approach side. All other
      // shafts recede into darkness beyond the end wall.
      if(x===0&&dir===-b.course.dir){
        b.box('cement',d+dir*5,x,6.85,4.4,.35,10,0x59585b)
        continue
      }
      const outer=d+dir*14
      b.box('gloom',outer,x,3.1,3.7,7.41,.26)
      b.box('cement',d+dir*7,x,6.55,3.65,.44,14,0x545658)
      for(const s of [-1,1])b.box('cement',d+dir*7,x+s*1.84,3.18,.065,7.21,14,0x474849)
      b.box('bed',d+dir*7,x,-.37,3.67,.2,14,0x4a4948)
      for(const s of [-1,1])b.box('steel',d+dir*7,x+s*railCentre(1.435),-.074,.075,.15,14,0x87847a)
    }
  }
}

export function gwangmyeongStation(b:Batch,st:Platform,_aprons:Apron[],labels:Signs,f:number,_gap:number,bench:Bench){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const hall=gwangmyeongLayout(st.d,b.course.dir)
  const t=hall.tracks.toSorted((a,b)=>a-b)
  const platforms=[[-13.65,-st.edge,f],[t[1]+1.72,t[2]-1.72,.57],[t[5]+1.72,t[6]-1.72,.57],[t[7]+st.edge,75.38,f]]
  const numbers=b.course.dir===1?[[5],[2,4],[3,1],[6]]:[[6],[1,3],[4,2],[5]]
  trackHall(b,hall)
  platforms.forEach(([l,r,h],i)=>platform(b,hall,l,r,h,numbers[i],labels,bench,survey))
  links(b,hall.center,platforms,labels,survey)
  atrium(b,hall)
  mouths(b,hall)
}
