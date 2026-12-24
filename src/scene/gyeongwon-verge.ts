import * as T from 'three'
import type {Platform} from '../course.ts'
import {type Batch,HALF,random} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {creeper as leaves,grassClump,vergeLand} from './verge.ts'
import {canvasMap} from './materials.ts'
import {gapAt} from './way.ts'
import {gweParked} from './gyeongwon-station.ts'

// Window observations Xvh-pNZYm0U 5–75 s, Xh5pBU8MKYw 3:46–7:53,
// csWeFl3leX8 0:10–0:50. Endpoints and seasonal cover are estimates.
// Each distance is signed from the station centre toward Wangsimni.
type Verge={code:string,start:number,end:number,side:number,offset?:number,wall?:'stripe'|'light'|'blue'|'screen'|'mesh',dense?:boolean,wood?:boolean,meadow?:boolean,brush?:boolean,climb?:number,planes?:boolean,willows?:boolean,crest?:boolean,turf?:boolean,hedge?:boolean,stones?:boolean}
const workFence=14.6
const strips:Verge[]=[
  // Bushes behind the thin green fence and a long blue hoarding (59625, 59626).
  {code:'K110',start:395,end:510,side:1,dense:true},
  {code:'K110',start:395,end:545,side:1,hedge:true},
  {code:'K110',start:440,end:560,side:1,offset:27,wall:'blue'},
  {code:'K110',start:495,end:616,side:-1,dense:true},
  {code:'K110',start:511,end:630,side:1,dense:true},
  {code:'K110',start:679,end:876,side:1,dense:true},
  {code:'K110',start:685,end:871,side:-1},
  {code:'K111',start:-973,end:-120,side:1,dense:true},
  // Overgrown bank up to the window sill, a green fence on top (59637-59644).
  {code:'K111',start:-640,end:-195,side:1,crest:true},
  {code:'K111',start:-987,end:-184,side:-1,dense:true},
  {code:'K111',start:113,end:702,side:-1,dense:true},
  // Saplings and weeds before the overgrown wall (59654-59656).
  {code:'K111',start:108,end:326,side:1,hedge:true},
  {code:'K111',start:264,end:695,side:1,dense:true,wood:true},
  {code:'K112',start:-681,end:-454,side:-1},
  {code:'K112',start:-416,end:-270,side:-1},
  {code:'K112',start:-681,end:-577,side:1,offset:workFence,wall:'screen'},
  {code:'K112',start:-577,end:-552,side:1,offset:workFence,wall:'mesh'},
  // Dry-laid stone revetment behind the grass past the church (59661).
  {code:'K112',start:-550,end:-484,side:1,offset:12.4,stones:true},
  {code:'K112',start:-481,end:-454,side:1,offset:workFence},
  {code:'K112',start:-337,end:-112,side:1,offset:35.8,wall:'blue'},
  {code:'K112',start:-76,end:84,side:1,offset:36.1},
  {code:'K112',start:183,end:294,side:1,offset:36.8,wall:'blue'},
  {code:'K112',start:318,end:452,side:-1},
  // Grass from the ballast on and thick scrub behind (59678, 59679).
  {code:'K112',start:300,end:528,side:1,meadow:true,dense:true},
  {code:'K112',start:300,end:610,side:1,turf:true},
  {code:'K112',start:465,end:600,side:1,hedge:true},
  {code:'K112',start:528,end:886,side:1,dense:true},
  {code:'K112',start:925,end:1141,side:1},
  {code:'K113',start:-1072,end:-132,side:1,dense:true},
  {code:'K113',start:-911,end:-174,side:-1},
  // Undergrowth climbs the foot of the riverside road wall (59692, 59693).
  {code:'K113',start:-560,end:-370,side:1,brush:true},
  // Creeper that swells over the top of its fence (59687, 59688, 59707).
  {code:'K113',start:-1078,end:-726,side:1,climb:1.75},
  {code:'K113',start:130,end:425,side:1,climb:.15},
  // Bushes behind the two-rail fence (59710).
  {code:'K113',start:470,end:690,side:1,climb:-.3},
  {code:'K114',start:800,end:1400,side:1,meadow:true,dense:true},
  // Willows and round crowns behind the meadow leave little of the river
  // (59734, 59736).
  {code:'K114',start:740,end:1300,side:1,willows:true},
  // Plane trees close the view of the river (59739, 59740).
  {code:'K115',start:-400,end:-235,side:1,meadow:true,planes:true},
  {code:'K115',start:178,end:705,side:1,wall:'stripe',dense:true},
  {code:'K115',start:176,end:667,side:-1,dense:true}
]

// Hanging shoots over the ribbed acoustic panels. Texture U measures the
// fall from the top of the wall and V follows the running line.
function creeper(b:Batch){
  const key='Gyeongwon ivy'
  if(b.kit.has(key))return key
  const rng=random(913724)
  const map=b.kit.keep(canvasMap(384,1024,(g,w,h)=>{
    for(let i=0;i<312;i++){
      const y=rng()*h,extent=(.054+rng()**2*.36)*(.73+.24*Math.cos(y*.037)+.18*Math.sin(y*.095))
      const lean=(rng()-.5)*.67
      const start=(rng()-.12)*25
      g.beginPath();g.moveTo(start,y)
      g.strokeStyle='#47512a';g.lineWidth=1.8
      g.lineTo(extent*w,y+lean*extent*w);g.stroke()
      for(let j=0;j<extent*94;j++){
        const u=rng()*extent*w,v=y+lean*u+(rng()-.5)*22
        const size=3.5+rng()*6.5
        g.fillStyle=['#354922','#657934','#405426','#768637','#83924d','#4b632a'][Math.floor(rng()*6)]
        g.save();g.translate(u,v);g.rotate(rng()*2.2-1.1)
        g.beginPath();g.moveTo(-size*.53,0)
        g.quadraticCurveTo(-size,-size*1.04,size*.36,-size*.46)
        g.lineTo(size*1.11,0);g.lineTo(size*.26,size*.43)
        g.quadraticCurveTo(-size*.96,size*.86,-size*.53,0);g.fill()
        g.restore()
      }
    }
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping
  b.kit.set(key,new T.MeshStandardMaterial({map,alphaTest:.39,roughness:1}))
  return key
}

function vegetation(b:Batch,st:Platform,strip:Verge,a:number,z:number){
  const c=b.course,s=c.dir
  const lo=Math.max(a,st.d+(s>0?strip.start:strip.end)*s)
  const hi=Math.min(z,st.d+(s>0?strip.end:strip.start)*s)
  if(hi<=lo)return
  const sign=strip.side*s,land=vergeLand.get(c)
  const outer=(d:number)=>strip.offset===undefined?(sign>0?gapAt(c,d):0):
    (s>0?0:gapAt(c,d))+s*(strip.offset-4.48)
  const along=(d:number)=>(d-st.d)*s
  const anchor=(d:number)=>outer(d)+sign*4.48
  const {wall}=strip
  if(wall==='screen'||wall==='mesh'){
    // Light green sound screen at the church, then a blue mesh belt
    // at the apartment site (Xvh-pNZYm0U, 40–52 s). Keep the spur visible.
    const screen=wall==='screen',height=screen?3.49:2.25
    const glass=screen?'Gyeongwon screen':'Gyeongwon mesh'
    if(!b.kit.has(glass))b.kit.set(glass,new T.MeshStandardMaterial({
      color:screen?0xa6c1bd:0x3b5990,roughness:.46,transparent:true,depthWrite:false,opacity:screen?.32:.69}))
    b.sweep('cement',lo,hi,[[-.1,-2.14],[-.1,.11],[.1,.11],[.1,-2.14]],0x8b918b,1.6,2,anchor)
    b.sweep(glass,lo,hi,[[0,screen?.09:.73],[0,height-.36],[sign*.16,height]],0xffffff,2,2,anchor)
    if(screen)for(const y of [.18,.89,1.66,2.42,3.11,3.47]){
      const x=y>3.2?sign*.175:0
      b.sweep('steel',lo,hi,[[x-.053,y],[x-.053,y+.083],[x+.053,y+.083],[x+.053,y]],
        y>3.2?0xbcaf48:0x98a9a4,1.6,2,anchor)
    }
    const start=Math.min(along(lo),along(hi))
    for(let j=Math.floor(start/2.58);j*2.58<=start+hi-lo+.01;j++){
      const d=st.d+s*j*2.58
      if(d<lo||d>=hi)continue
      b.box('steel',d,anchor(d),height/2-.2,.135,height-.28,.124,0x7f9490)
      b.box('steel',d,anchor(d)+sign*.087,height-.2,.121,.464,.117,0x7f9490,0,0,-sign*.4)
    }
  }else if(wall){
    const stripe=wall==='stripe',blue=wall==='blue'
    const height=blue?1.85:stripe?2.92:2.51
    const face=blue?0x4f7596:stripe?0xb0a88b:0xc2c5b6
    b.sweep('cement',lo,hi,[[-.11,-3.41],[-.11,.19],[.11,.19],[.11,-3.41]],0x98958b,1.4,2,anchor)
    b.sweep('base',lo,hi,[[-.078,.15],[-.078,height],[.078,height],[.078,.15]],face,1.8,2,anchor)
    for(let j=0;j<17;j++){
      const y=.21+(height-.24)*j/17
      const bar=stripe&&(j===8||j===9||j===14)
      b.sweep('base',lo,hi,[[-sign*.08,y],[-sign*.114,y+.017],[-sign*.099,y+(bar?.151:.032)]],
        bar?0x609877:blue?0x486281:0x857f70,1.1,2,anchor)
    }
    if(!blue&&typeof document!=='undefined'){
      const vine=creeper(b)
      b.sweep(vine,lo,hi,[[-sign*.15,height+.091],[-sign*.25,height-.22],[-sign*.27,height-2.09]],0xffffff,5,1.7,anchor,
        undefined,false,undefined,st.d)
    }
    const start=Math.min(along(lo),along(hi))
    for(let j=Math.floor(start/3.17);j*3.17<=start+hi-lo+.01;j++){
      const d=st.d+s*j*3.17
      if(d<lo||d>=hi)continue
      const x=anchor(d)
      b.box('steel',d,x,height/2,.243,height+.16,.113,0x686f6b)
      if(stripe&&j%17===0){
        const q=x-sign*.157
        b.box('base',d,q,1.77,.12,.94,.96,0x75907a)
        b.box('paint',d,q-sign*.074,1.77,.052,.79,.78,0xd6d6c6)
      }
    }
  }
  if(strip.crest){
    const ramp=(d:number)=>Math.min(1,Math.max(.05,Math.min(along(d)-strip.start,strip.end-along(d))/25))
    const x=(d:number)=>outer(d)+sign*2.7
    const rise=(d:number,_:number,y:number)=>y<=-.6?y:-.6+(y+.6)*ramp(d)
    // Leaves cover all of the slope.
    if(typeof document!=='undefined')leaves(b)
    const slope=bank.map(([o,y])=>[sign*o,y] as [number,number])
    b.sweep('creeper',lo,hi,sign>0?slope:slope.reverse(),0xb9c69a,3,4,x,undefined,false,undefined,st.d,rise)
    const f=(d:number)=>outer(d)+sign*9.2
    if(!b.kit.has('Gyeongwon crest'))b.kit.set('Gyeongwon crest',new T.MeshStandardMaterial({
      color:0x5fa586,roughness:.6,transparent:true,depthWrite:false,opacity:.5,side:T.DoubleSide}))
    b.sweep('Gyeongwon crest',lo,hi,[[0,1.6],[0,3.2]],0xffffff,2,6,f,undefined,false,undefined,st.d,rise)
    for(const y of [1.75,2.45,3.17])for(const q of [[y,y+.045],[y+.045,y]])
      b.sweep('steel',lo,hi,[[0,q[0]],[0,q[1]]],0x4fa07c,2,6,f,undefined,false,undefined,st.d,rise)
    const start=Math.min(along(lo),along(hi))
    for(let j=Math.ceil(start/2.5);j*2.5<=start+hi-lo;j++){
      const d=st.d+s*j*2.5,y=rise(d,0,2.4)
      if(d>=lo&&d<hi)b.box('steel',d,f(d),y,.07,1.6,.07,0x3f8f6c)
    }
  }
  if(strip.stones){
    // Seven courses, each set back a little, slumped halfway along. Loose
    // blocks stand proud of a dark core.
    const top=(d:number)=>{
      const u=along(d)-strip.start
      return Math.min(1,u/3,(strip.end-strip.start-u)/3)*(1-.42*Math.exp(-(((u-37)/4.5)**2)))
    }
    for(let i=0;i<7;i++){
      const o=sign*i*.11,y=-.75+i*.33
      const p:[number,number][]=[[o,y],[o,y+.31],[o+sign*.13,y+.33]]
      b.sweep('cement',lo,hi,sign>0?p:p.reverse(),0x6d6f69,1.1,3,anchor,undefined,false,undefined,st.d,
        (d,_,h)=>-.75+(h+.75)*Math.max(.03,top(d)))
    }
    for(let n=Math.floor(Math.min(along(lo),along(hi))/.86);n*.86<Math.max(along(lo),along(hi));n++)for(let i=0;i<7;i++){
      const rng=random(Math.imul(n*7+i,2654435761)),d=st.d+s*(n+i%2*.5)*.86,k=Math.max(.03,top(d))
      if(d<lo||d>=hi||rng()<.05)continue
      const grey=0x86+Math.floor(rng()*0x34)
      b.box('cement',d,anchor(d)+sign*(i*.11+.06-rng()*.09),-.75+(i+.5)*.33*k,.26,.27*k,.68+rng()*.16,grey<<16|grey+1<<8|grey-5)
    }
    const soil:[number,number][]=[[sign*.72,1.52],[sign*3.6,1.7],[sign*4.4,-1.2]]
    if(typeof document!=='undefined')leaves(b)
    b.sweep('creeper',lo,hi,sign>0?soil:soil.reverse(),0xb9c69a,3,4,anchor,undefined,false,undefined,st.d,
      (d,_,h)=>-.75+(h+.75)*Math.max(.03,top(d)))
  }
  if(strip.turf||strip.hedge){
    // Low grass and weeds from the ballast to the foot of the viaduct.
    if(typeof document!=='undefined')leaves(b)
    const p:[number,number][]=[[sign*2.5,-.62],[sign*3.2,-.56],[sign*(strip.hedge?7.3:8.4),-.56],[sign*(strip.hedge?7.6:8.8),-1.4]]
    b.sweep('creeper',lo,hi,sign>0?p:p.reverse(),0xc4d08e,1.3,4,outer,undefined,false,undefined,st.d)
  }
  // Round street trees and pines behind the fence.
  const plantBehind=(d:number,h:number,rng:()=>number)=>{
    const p=b.coord(d,outer(d)+sign*(11.4+rng()*2.6),0)
    if(land&&!land.plantingClear(p.x,p.z,3))return
    tree(b,p.x,land?.ground?.(p.x,p.z)??p.y,p.z,h,rng,h*.62)
  }
  const low=Math.min(along(lo),along(hi)),high=Math.max(along(lo),along(hi))
  const thick=!!strip.dense
  for(let n=Math.floor(low);n<=high;n++){
    const rng=random(Math.imul(n,1337231)+strip.side*51257+st.stop.code.charCodeAt(3)*23759)
    const d=st.d+s*(n+rng())
    if(d<lo||d>=hi)continue
    const patch=.47+.27*Math.sin(n*.157)+.24*Math.sin(n*.43)+.11*Math.cos(n*.84)
    if(strip.crest){
      const u=along(d),k=Math.min(1,Math.max(.05,Math.min(u-strip.start,strip.end-u)/25))
      for(const o of [.5,1.7,3,4.4,5.9]){
        if(rng()<.12)continue
        // Crowns stand on the slope itself, tree() sinks low thickets.
        const q=o+rng()*.9,h=.9+rng()**2*1.2
        const p=b.coord(d+rng(),outer(d)+sign*(2.7+q),-.6+(bankTop(q)+.6)*k+h*.14)
        tree(b,p.x,p.y,p.z,h,rng,1.9+rng()*1.3,true)
      }
      if(n%7===0){
        const h=5+rng()*3
        plantBehind(d,h,rng)
      }
      for(let k=0;k<3;k++)grassClump(b,d+.3*k,outer(d)+sign*(2.45+rng()*.6),-.6,.25+rng()*.4,rng)
      continue
    }
    if(strip.stones){
      for(let k=0;k<4;k++)grassClump(b,d+.25*k,anchor(d)-sign*(.3+rng()*3.2),-.66,.25+rng()**2*.6,rng)
      if(rng()<.3){
        const p=b.coord(d,anchor(d)+sign*(rng()<.6?1.6+rng()*1.6:-.5),rng()<.6?1.4:-.6)
        tree(b,p.x,p.y,p.z,.9+rng()*1.1,rng,1.7+rng()*1.3,true)
      }
      // Broad crowns over the wall, in front of the flats.
      if(n%6===0){
        const p=b.coord(d,anchor(d)+sign*(5.5+rng()*4),1),h=9.5+rng()*4
        if(!land||land.plantingClear(p.x,p.z,3))tree(b,p.x,land?.ground?.(p.x,p.z)??p.y,p.z,h,rng,h*.66)
      }
      continue
    }
    if(strip.hedge){
      // Taller towards the far end, where the shoots of the wall meet them.
      const grown=Math.min(1,(along(d)-strip.start)/90)
      for(const k of [0,.5])if(rng()<.62+.3*grown){
        const p=b.coord(d+k,outer(d)+sign*(4.6+rng()*1.5),-.64)
        tree(b,p.x,p.y,p.z,1.2+grown*.7+rng()**2*1.7,rng,1.8+rng()*1.1,true)
      }
      for(let k=0;k<4;k++)grassClump(b,d+.25*k,outer(d)+sign*(2.5+rng()*1.9),-.6,.2+rng()**2*.55,rng)
      continue
    }
    if(strip.turf){
      for(let k=0;k<4;k++)grassClump(b,d+.25*k,outer(d)+sign*(2.7+rng()*4.5),-.58,.12+rng()**3*.6,rng)
      // Shrubs close the far edge of the grass, as high as a person (59678).
      if(rng()<.62){
        const p=b.coord(d,outer(d)+sign*(7+rng()*1.5),-.6)
        tree(b,p.x,p.y,p.z,1.7+rng()**2*2.2,rng,2+rng()*1.6,true)
      }
      continue
    }
    if(strip.climb!==undefined){
      if(n%3===2)continue
      const p=b.coord(d,outer(d)+sign*(3.2+rng()*.25),strip.climb)
      tree(b,p.x,p.y,p.z,1.35+rng()**2*1.1,rng,1.9+rng()*.9,true)
      for(let k=0;k<2;k++)grassClump(b,d+.4*k,outer(d)+sign*(2.5+rng()*.35),-.5,.3+rng()*.4,rng)
      continue
    }
    if(strip.brush){
      for(const k of [0,.5]){
        const p=b.coord(d+k,outer(d)+sign*(2.72+rng()*.2),-.62)
        tree(b,p.x,p.y,p.z,1.3+rng()**2*2.2,rng,1.3+rng()*.5,true)
      }
      for(let k=0;k<4;k++)grassClump(b,d+.3*k,outer(d)+sign*(2.42+rng()*.3),-.6,.3+rng()*.5,rng)
      continue
    }
    if(strip.offset===workFence){
      // Close to the 405493977 buffer stop, low scrub covers the ground
      // on both sides. Keep it below rail height near the wheels.
      const q=anchor(d)-sign*(.74+rng()*.64),p=b.coord(d,q,-.84)
      if(rng()<patch+.4)tree(b,p.x,p.y,p.z,.87+rng()*1.07,rng,1.73+rng()*1.16,true)
      for(let k=0;k<4;k++)grassClump(b,d+.23*k,q-sign*rng()*1.01,-.68,.48+rng()*.65,rng)
    }else if(!strip.offset&&rng()<patch+.12){
      const q=outer(d)+sign*(2.96+rng()*.43)
      for(let k=0;k<3;k++)grassClump(b,d+.29*k,q,-.61,.15+rng()*.49,rng)
    }
    const h=1.36+rng()**2*(thick?2.69:1.26)
    const plant=(offset:number,height:number,width:number,tall=false)=>{
      const pt=b.coord(d,outer(d)+sign*offset,-.78)
      if(land&&!land.plantingClear(pt.x,pt.z,width))return
      const y=land?.ground?.(pt.x,pt.z)??pt.y
      tree(b,pt.x,y,pt.z,height,rng,width,!tall)
    }
    if(strip.willows){
      if(n%2===0)plant(10.5+rng()*8,7+rng()**2*4.5,5.4+rng()*2.8,true)
      // A second row nearer the river closes the gaps between the crowns.
      else plant(20+rng()*7,8+rng()*4,6+rng()*2.6,true)
      continue
    }
    if(rng()<patch+(thick?.36:-.11))plant(5.63+rng()*1.6,h,1.41+rng()*2.54)
    if(thick&&rng()<.48)plant(8.08+rng()*2.55,2.77+rng()*3.63,3.23+rng()*3.43)
    // Window view of the stretch past Ichon: the crowns close up and hide
    // the buildings behind.
    if(strip.wood){
      if(n%3===0)plant(8.6+rng()*2,6.4+rng()*3,5.2+rng()*2.4,true)
      if(n%4===0)plant(12+rng()*3,9+rng()*4,6.4+rng()*2.6,true)
    }
    if(strip.planes&&n%4===0)plant(9.4+rng()*2.4,10.5+rng()*3.4,6.8+rng()*2.2,true)
    // Tall grass with white umbels between Oksu and Eungbong.
    if(strip.meadow)for(let k=0;k<3;k++){
      const o=3.4+rng()*4.4
      grassClump(b,d+.3*k,outer(d)+sign*o,-.7,.75+rng()*.7,rng)
    }
    if(thick&&n%6===0)plant(12.44+rng()*3.16,6.72+rng()*4.33,4.78+rng()*3.16,true)
  }
}

// Section of the overgrown bank past Yongsan, offsets from its foot.
const bank=[[0,-.6],[2.2,.5],[5.4,1.7],[8,1.7],[9.5,-1]] as const
function bankTop(o:number){
  for(let i=1;i<bank.length;i++){
    const [u,y]=bank[i-1],[v,h]=bank[i]
    if(o<=v)return y+(h-y)*Math.max(0,o-u)/(v-u)
  }
  return -1
}

const inscription=new T.PlaneGeometry()
function hangangChurch(b:Batch){
  // OSM 412420710. Retain the actual skew to the rails, with the name
  // spanning five relief panels on the brick side (window view at 40 s).
  const yaw=.445,co=Math.cos(yaw),si=Math.sin(yaw)
  const point=(u:number,h:number,v:number)=>new T.Vector3(287+co*u+si*v,19.09+h,5157-si*u+co*v)
  const box=(key:string,u:number,h:number,v:number,w:number,l:number,d:number,color:number)=>{
    const p=point(u,h,v)
    b.block(key,p.x,p.y,p.z,w,l,d,color,yaw)
  }
  const brick=0x836359,cream=0xc8c5bd
  box('base',0,6.21,0,50.8,16.41,33,brick)
  box('cement',0,14.69,0,51.36,.57,33.47,cream)
  box('base',3,16.22,4,31,2.54,16.51,0xafb0a5)
  for(let i=-2;i<=2;i++)box('base',i*7.55,8.64,-16.85,7.06,11.33,.81,i%2?0x84655a:brick)
  for(const s of [-1,1]){
    box('base',s*22.2,7.81,0,6.79,15.74,34.72,cream)
    box('base',s*22.27,8.43,-17.52,4.67,13.62,.11,0x475e6a)
    for(let k=-1;k<=1;k++)box('steel',s*22.27+k*1.31,8.41,-17.65,.112,13.56,.18,0xb7bab0)
    for(let i=0;i<4;i++){
      box('steel',s*22.27,3.1+i*3.31,-17.62,4.8,.21,.14,0xb9b9b6)
      box('base',s*25.64,2.44+i*3.31,0,.18,1.81,30.5,0x405561)
      for(let j=-6;j<=6;j++)box('steel',s*25.74,2.44+i*3.31,j*2.23,.16,1.86,.14,0xc1c3be)
    }
  }
  if(typeof document!=='undefined'){
    const key='Gyeongwon Hangang Church'
    if(!b.kit.has(key)){
      const map=b.kit.keep(canvasMap(1536,128,(g,w,h)=>{
        const spacing=w/5
        g.textAlign='center';g.textBaseline='middle'
        g.font='bold 83px sans-serif'
        for(const [i,ch] of [...'한강교회'].entries()){
          g.fillStyle='#352e2b';g.fillText(ch,(i+1.5)*spacing+4,h*.55)
          g.fillStyle='#f1ebdc';g.fillText(ch,(i+1.5)*spacing,h*.52)
        }
        g.fillStyle='#3068a9';g.fillRect(spacing*.5-8,9,16,103)
        g.fillStyle='#ad584d';g.fillRect(spacing*.5-37,31,74,15)
      }))
      b.kit.set(key,new T.MeshStandardMaterial({map,alphaTest:.41,roughness:.72}))
    }
    b.ownSign(key)
    b.add(inscription,key,new T.Matrix4().makeRotationY(Math.PI+yaw)
      .scale(new T.Vector3(37.75,3.15,1)).setPosition(point(0,12.16,-17.31)),0xffffff)
  }
}

function ichonWorks(b:Batch){
  // The dated aerial still shows works in OSM 412420707. The July
  // train window instead shows finished glazing, red scaffolding at the
  // end bays and a blue sheet around the stair core. Heights estimated.
  const rng=random(412420707),ivory=0xc6c8c5
  const tower=(x:number,z:number,levels:number)=>{
    const height=levels*2.84,top=19.26+height
    b.block('base',x,18.2+height*.5,z,16.62,height+2.12,30.51,ivory)
    b.block('base',x,top+.85,z+6.5,7.63,2.15,8.76,0x848d92)
    b.block('cement',x,top,z,16.97,.45,30.88,0xb4bab7)
    for(const s of [-1,1]){
      const v=z+s*15.34,u=x+s*8.42
      b.block('base',x,top-height*.5,v,16.55,height,.16,0x667887)
      b.block('base',u,top-height*.5,z, .19,height,29.95,0x536878)
      for(let j=-2;j<=2;j++)b.block('cement',x+j*3.82,top-height*.5,v+s*.23,.54,height,.56,ivory)
      for(let j=-4;j<=4;j++)b.block('cement',u+s*.16,top-height*.5,z+j*3.58,.55,height,.49,ivory)
      for(let i=0;i<levels;i++){
        const h=19.67+i*2.84
        b.block('base',x,h,v+s*.11,16.65,1.12,.23,0xa7acae)
        b.block('base',u+s*.09,h,z,.22,1.09,30.32,0xa6aeb2)
        if(rng()<.45)b.block('base',x+(rng()<.5?5.76:-5.76),h+1.42,v+s*.1,3.18,1.69,.042,0xa8b6b9)
      }
    }
    for(const u of [x-7.93,x+7.97]){
      b.block('base',u,top-height*.5,z-15.91,2.76,height,.28,0xa9534e)
      for(let i=0;i<levels;i++)b.block('steel',u,19.57+i*2.84,z-16.08,2.86,.087,.12,0x864740)
    }
    b.block('base',x-8.93,top-height*.5,z-9.62,.15,height,8.16,0x46618b)
  }
  tower(373,5185,19)
  tower(373,5217,19)
}

// The long shed beside Dongjak Bridge has a low grey pitched roof and
// shallow loading apron. Its doors face the road behind the storage tracks.
function seobinggoStore(b:Batch,st:Platform){
  const c=b.course,dir=c.dir
  const at=(u:number)=>st.d+dir*u
  const x=(q:number)=>dir===1?q:gapAt(c,at(-320))-q
  const centre=at(-321)
  b.box('cement',centre,x(21.92),-.85,13.87,1.08,134,0x91877b)
  b.box('base',centre,x(21.92),1.92,11.63,4.5,130.62,0xa6aaa0)
  for(const sign of [-1,1]){
    b.box('steel',centre,x(21.92+sign*3.16),4.76,6.58,.21,132.64,0x919892,0,0,-sign*dir*.186)
    b.box('steel',centre,x(21.92+sign*6.39),4.13,.15,.24,132.85,0x6b756e)
    const d=at(-321+sign*65.42)
    for(let i=0;i<8;i++)b.box('base',d,x(21.92),4.16+i*.148,11.69-i*1.48,.17,.23,0xa1a79e)
  }
  for(let i=0;i<39;i++){
    const d=at(-385+i*3.35)
    b.box('steel',d,x(16.08),1.94,.12,4.48,.083,0x65716f)
    if(i%3===0)b.box('steel',d,x(16.03),1.72,.104,4.2,.122,0x777b74)
    // Pairs of high windows between the ribs, inside the eave overhang.
    if(i<38&&i%3!==2){
      const bay=at(-385+(i+.5)*3.35)
      b.box('base',bay,x(16.08),3.23,.09,.88,2.85,i%3?0x536671:0x60737a)
      b.box('steel',bay,x(16.02),3.23,.06,.92,.085,0xb4bbb5)
      b.box('steel',bay,x(16.03),2.76,.15,.09,3.01,0x747e79)
    }
    if(i%4===0)b.box('base',d,x(27.79),1.17,.14,3.13,3.12,0x5c645b)
  }
  b.box('base',at(-364),x(32.24),-.85,8.5,.47,56.3,0x7d7b6f)
  for(let n=0;n<9;n++){
    const d=at(-376+n*5.22)
    gweParked(b,d,x(31.82),-.61,dir*HALF,n%4?'sedan':'van',n%2?0xc6cac4:0x454b4f)
  }
  const rng=random(16389)
  b.box('base',at(-197),x(44),-.92,14,.42,86,0x858375)
  for(let n=0;n<11;n++){
    const d=at(-235+n*7.58)
    gweParked(b,d,x(43.19+rng()),-.64,dir*(HALF+rng()*.12),n%3===0?'van':'truck',n%3===2?0x2367a0:0xdadcd6)
  }
  const rng2=random(475311)
  for(let i=0;i<44;i++){
    const d=at(-393+i*3.24)
    const height=19.85+(b.coord(d,x(51),0).x-575)*.00191-b.frame(d).y
    b.box('base',d,x(51),height-.57,17,1.08,3.28,0x61615d)
    if(i>=17&&i<=21)continue
    for(const u of [45.51,56.41]){
      const q=x(u),pt=b.coord(d,q,0)
      const road=19.85+(pt.x-575)*.00191
      b.box('base',d,q,road-pt.y-.56,5.89,1.08,3.28,0x64645d)
      b.box('paint',d+.03,q,road-pt.y-.011,5.22,.023,.079,white)
      if(rng2()<.21)continue
      const paint=[0xdcdcd9,0xbcb5b0,0x34373c,0x464e60,0xb6bbbe][Math.floor(rng2()*5)]
      gweParked(b,d+1.45,q,road-pt.y-.018,u===45.51?HALF:-HALF,rng2()<.34?'suv':'sedan',paint)
    }
  }
  dongbinggo(b)
}

const white=0xe2e1db
function dongbinggo(b:Batch){
  // OSM 1571979552 is the grounds (building=no), not a 177 by 128 m
  // office block. Restore the adjoining parking, football pitch 364000410
  // and the patch of bare earth on the west side of Dongbinggo park.
  const rng=random(1571979539),land=vergeLand.get(b.course)
  const level=(x:number,z:number)=>land?.ground?.(x,z)??19.75
  const x=552.64,z=5239.1,y=20.04
  b.block('base',x,y-.75,z,36.17,1.5,20.91,0x50754b)
  for(let i=-8;i<=8;i++)b.block('base',x+i*2,y+.012,z,2,.021,19,i%2?0x4b7847:0x4e7b4c)
  for(const side of [-1,1]){
    b.block('paint',x+side*16.8,y+.034,z,.13,.02,18.67,white)
    b.block('paint',x,y+.034,z+side*9.33,33.6,.02,.13,white)
    b.block('paint',x+side*13.2,y+.034,z,.126,.02,9.19,white)
    b.block('paint',x+side*16.8,y+2.11,z,.102,.127,4.27,white)
    for(const sign of [-1,1]){
      b.block('paint',x+side*16.8,y+1.08,z+sign*2.08,.122,2.12,.122,white)
      b.block('paint',x+side*15,y+.035,z+sign*4.59,3.73,.021,.12,white)
    }
    for(let k=-18;k<=18;k+=4)b.block('steel',x+k,y+1.49,z+side*10.37,.078,3.07,.078,0x265842)
    for(let k=-7.8;k<=7.8;k+=2.6)b.block('steel',x+side*18,y+1.51,z+k,.078,3.09,.078,0x265842)
    b.block('steel',x,y+3,z+side*10.37,36,.083,.084,0x265842)
    b.block('steel',x+side*18,y+3,z,.084,.083,20.74,0x265842)
  }
  b.block('paint',x,y+.035,z,.129,.023,18.67,white)
  for(let n=0;n<32;n++){
    const angle=2*Math.PI*n/32
    b.block('paint',x+Math.sin(angle)*3.5,y+.034,z+Math.cos(angle)*3.5,.72,.023,.133,white,angle)
  }
  const p=(u:number,v:number)=>new T.Vector3(u,level(u,v)+.16,v)
  for(let u=507;u<568;u+=5)for(let v=5257;v<5319;v+=5){
    if(Math.hypot(u-536,v-5286)>31)continue
    b.quad('stone',p(u,v),p(u,v+5),p(u+5,v+5),p(u+5,v),0xbc9e79,3.4)
  }
  for(let n=0;n<135;n++){
    const angle=(n+rng())/135*Math.PI*2,r=34+rng()*8
    const u=535+r*Math.sin(angle),v=5286+r*Math.cos(angle)
    if(v<5256||u<499)continue
    if(land&&!land.plantingClear(u,v,3.84))continue
    tree(b,u,level(u,v),v,4.59+rng()*5.88,rng,3.18+rng()*4.62)
  }
}

// The east end of the yard is framed by a service lane (913603061)
// and small metal-roofed sheds. The parking, roof outlines and shrubs
// are estimated from the orthophoto, not the rectangular infill layer.
function seobinggoLane(b:Batch){
  const land=vergeLand.get(b.course),rng=random(913603061)
  const ground=(x:number,z:number)=>land?.ground?.(x,z)??19.44
  const route=[[1384.36,5146.15],[1351.12,5149.5],[1332.39,5152.1],[1281.18,5155.16],
    [1254.39,5158],[1224.04,5162.01],[1191.31,5170.05],[1174.48,5170.05]]
  for(let i=1;i<route.length;i++){
    const [x,z]=route[i-1],[u,v]=route[i]
    const pieces=Math.ceil((x-u)/6)
    const p=(j:number,q:number,h=0)=>{
      const a=x+(u-x)*j/pieces,t=z+(v-z)*j/pieces+q
      return new T.Vector3(a,Math.max(19.47,ground(a,t)+.15)+h,t)
    }
    for(let j=0;j<pieces;j++){
      b.quad('base',p(j,-2.27),p(j+1,-2.27),p(j+1,2.27),p(j,2.27),0x716e67,3)
      for(const q of [-2.27,2.27])b.quad('stone',p(j,q),p(j+1,q),p(j+1,q*1.34,-1.45),p(j,q*1.34,-1.45),0x958674,1.52)
      if(i<2&&j===0)continue
      const a=p(j,-2.52),z=p(j+1,-2.52)
      b.rod('steel',a,a.clone().setY(a.y+1.09),.046,0x535953)
      for(const h of [.41,.96])b.rod('steel',p(j,-2.52,h),p(j+1,-2.52,h),.027,0x7b8079)
      if(i<6&&rng()<.81)tree(b,z.x,z.y-.36,z.z-1.41,.9+rng()*1.28,rng,2.16+rng()*1.84,true)
    }
  }
  const roofs=[0x738796,0xb9beb8,0xa5a396,0x939e9d,0x526981,0x878176]
  const shed=(x:number,z:number,w:number,l:number,h:number,index:number)=>{
    const y=ground(x,z)
    b.block('cement',x,y-.72,z,w+.65,1.81,l+.67,0xa49d8b)
    b.block('base',x,y+h/2,z,w,h,l,index%3===1?0x8f6a52:0xbab9ae)
    b.block('steel',x,y+h+.18,z,w+.38,.36,l+.44,roofs[index%roofs.length])
    const sign=z<5140?1:-1,q=z+sign*(l/2+.084)
    for(let j=1;j<w-1;j+=2.83){
      const u=x-w/2+j+.5
      if(j<3.5)b.block('base',u,y+1.36,q,1.52,2.27,.18,0x5b605b)
      else{
        b.block('base',u,y+1.84,q,1.64,.85,.17,0x465455)
        b.block('steel',u,y+1.84,q+.11*sign,.058,.91,.08,0x909795)
      }
    }
  }
  const lots=[
    [1063,5118,35,9,4.36],[1113,5118,16,8.5,3.86],[1130,5119,16,7.7,3.76],
    [1146,5121,14,7.2,3.05],[1197,5122,9,7.6,3.44],[1210,5122,12,6.14,3.02],
    [1162,5182,16,8,3.55],[1182,5180,17,9,4.6],[1202,5177,18,9,3.54],
    [1227,5172,17,8,4.08],[1247,5169,17,7,3.7],[1259,5166,6,7,3.21],
    [1184,5193,20,13,3.51],[1204,5192,14,14,3.2],[1226,5187,22,12,3.1],
    [1248,5182,21,13,3.23],[1267,5177,13,12,3.61],[1287,5167,14,12,6.77]
  ]
  for(const [i,[x,z,w,l,h]] of lots.entries())shed(x,z,w,l,h,i)
  // Keep the portal itself and the open forecourt of the crossing clear.
  for(let i=0;i<188;i++){
    const x=1156+rng()*217,z=5161+rng()*69
    if(x+z>6528&&x<1304||x+z>6560||x>=1296&&x+z<6502)continue
    if(z<5173&&x<1301||lots.some(([a,v,w,l])=>Math.abs(x-a)<w/2+2&&Math.abs(z-v)<l/2+2))continue
    if(land&&!land.plantingClear(x,z,4))continue
    tree(b,x,ground(x,z),z,2.91+rng()*4.8,rng,3.74+rng()*3.88,true)
  }
}

// OSM 471832319 and Seoul Institute aerial 06P02201Dc32000. The
// tree-lined square is split by the two one-way legs of Wangsimni Plaza
// Road. Use small patches to keep paving flush with the sloping terrain.
function wangsimniPlaza(b:Batch){
  const land=vergeLand.get(b.course),rng=random(471832319)
  const pos=(t:number,q:number,h=0)=>{
    const x=5342+.987*q-.16*t,z=518-.16*q-.987*t
    return new T.Vector3(x,(land?.ground?.(x,z)??21.12)+h,z)
  }
  for(let j=-13;j<24;j++){
    const t=j*3.35
    if(t>=-3.36&&t<23.4)continue
    const p=(a:number,k:number)=>{
      const lo=t<0?-131-a*.28:-131
      const hi=t<0?-75+a*.91:-67
      return pos(a,lo+(hi-lo)*k/12,.18)
    }
    for(let i=0;i<12;i++){
      b.quad('base',p(t,i),p(t,i+1),p(t+3.35,i+1),p(t+3.35,i),j%2?0xc1beb3:0x949694,2.2)
    }
  }
  // Diagonal walk at the entrance, inside the existing stop lines.
  b.block('paint',5291.74,21.83,526.48,14.94,.03,12.17,0x9a3d32,-.023)
  for(const side of [-1,1])for(let j=-7;j<=7;j++){
    if(j===0&&side<0)continue
    b.block('paint',5291.74+j*.85,21.856,526.48+side*j*.67,2.63,.022,.48,0xe6e0d4,side*.903)
  }
  // Stepped circular outdoor stage and adjoining rows of plane trees.
  const stage=pos(58,-81)
  for(let i=0;i<4;i++){
    const r=10.1-i*.91
    for(let k=0;k<28;k++){
      const a=k*Math.PI/14
      b.block('granite',stage.x+r*Math.sin(a),stage.y+.07+i*.19,stage.z+r*Math.cos(a),
        2.35,.36,1.04,i%2?0x918679:0xb8a798,a)
    }
  }
  b.block('base',stage.x,stage.y+.24,stage.z,11.82,.78,11.82,0x875a43)
  for(const q of [-128,-124,-71])for(let t=-57;t<84;t+=4.87){
    if(t> -16&&t<27||q===-71&&t<73||t< -31&&q===-128)continue
    const p=pos(t,q+rng()*2)
    if(land&&!land.plantingClear(p.x,p.z,5.81))continue
    tree(b,p.x,p.y,p.z,6.04+rng()*3.68,rng,5.47+rng()*2.71)
  }
  for(let j=0;j<56;j++){
    const t=rng()*42-56,q=-82+rng()*23
    const p=pos(t,q)
    if(q< -77+t*.86||land&&!land.plantingClear(p.x,p.z,4.51))continue
    tree(b,p.x,p.y,p.z,2.11+rng()*4.11,rng,3.17+rng()*2.6,true)
  }
}

function eungbongSquare(b:Batch){
  // Gwanghui Middle School field (OSM 468972093) sits on the terrace
  // above the station driveway. The retaining wall follows the school,
  // not the curve of the railway.
  const yaw=.157,co=Math.cos(yaw),si=Math.sin(yaw)
  const box=(mat:string,u:number,v:number,y:number,w:number,h:number,l:number,color:number)=>
    b.block(mat,5007.4+co*u+si*v,y,1603.6-si*u+co*v,w,h,l,color,yaw)
  box('cement',0,0,16.28,55.66,10.97,81.12,0x9f9a8b)
  box('base',0,0,21.83,55.72,.18,81.18,0x4c7b49)
  for(let j=-5;j<=5;j++)box('base',0,7*j,21.93,53,.06,7,j%2?0x537f4b:0x4e774a)
  for(const side of [-1,1]){
    box('paint',side*25,0,21.99,.19,.04,75.12,white)
    box('paint',0,side*37.5,21.99,50,.04,.17,white)
    box('paint',0,side*28.5,21.99,21,.04,.15,white)
    box('paint',0,side*37.5,24.22,6.16,.15,.14,white)
    for(const x of [-1,1]){
      box('paint',x*10.5,side*33,21.99,.15,.04,9,white)
      box('paint',x*3,side*37.5,23.05,.15,2.4,.14,white)
    }
    for(let j=-40;j<=40;j+=4)box('steel',side*27.81,j,18.96,.24,13.69,.19,0x365843)
    box('steel',side*27.81,0,25.64,.18,.18,80.4,0x365843)
    for(const y of [15.01,17.37,19.56,21.47])box('base',side*27.82,0,y,.18,.24,81,0x887d70)
  }
  box('paint',0,0,21.99,50,.04,.19,white)
  for(let i=0;i<32;i++){
    const a=i*Math.PI/16
    b.block('paint',5007.4+Math.sin(a)*6,21.99,1603.6+Math.cos(a)*6,1.21,.04,.17,white,a)
  }
  // Service aisle 476100291 / 1506839730 past the school frontage.
  const land=vergeLand.get(b.course),rng=random(1506839730)
  const lane=[[5043,1644],[5023,1671],[5021,1680],[5013,1693],[4990,1731],[4987,1737],[4973,1769],[4961,1794]]
  for(let j=1;j<lane.length;j++){
    const [x,z]=lane[j-1],[u,v]=lane[j]
    const n=Math.ceil(Math.hypot(x-u,z-v)/4.6)
    const p=(k:number,q:number)=>{
      const a=x+(u-x)*k/n+q,t=z+(v-z)*k/n+.51*q
      return new T.Vector3(a,(land?.ground?.(a,t)??13)+.18,t)
    }
    for(let k=0;k<n;k++){
      const left=j<3?-1.93:-4.08
      b.quad('base',p(k,left),p(k+1,left),p(k+1,3),p(k,3),0x69665d,2)
      const t=p(k,5.17)
      if(!land||land.plantingClear(t.x,t.z,3.5))tree(b,t.x,t.y-.23,t.z,3+rng()*3.3,rng,3.3+rng()*1.32)
    }
  }
}

export function gyeongwonVerge(b:Batch,a:number,z:number){
  const c=b.course
  if(!b.kit.has?.('Seoul foliage'))return
  for(const strip of strips){
    const st=c.stations.find(p=>p.stop.code===strip.code)
    if(st)vegetation(b,st,strip,a,z)
  }
  const st=c.stations.find(p=>p.stop.code==='K112')
  if(st&&st.d-610*c.dir>=a&&st.d-610*c.dir<z)hangangChurch(b)
  if(st&&st.d-529*c.dir>=a&&st.d-529*c.dir<z)ichonWorks(b)
  if(st&&st.d-321*c.dir>=a&&st.d-321*c.dir<z)seobinggoStore(b,st)
  if(st&&st.d+324*c.dir>=a&&st.d+324*c.dir<z)seobinggoLane(b)
  const wang=c.stations.find(p=>p.stop.code==='K116')
  if(wang&&wang.d>=a&&wang.d<z)wangsimniPlaza(b)
  const eung=c.stations.find(p=>p.stop.code==='K115')
  if(eung&&eung.d+115*c.dir>=a&&eung.d+115*c.dir<z)eungbongSquare(b)
}
