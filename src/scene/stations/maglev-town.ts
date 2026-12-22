import {ShapeUtils,Vector2,Vector3} from 'three'
import type {Batch} from '../geometry.ts'
import type {LightMode} from '../materials.ts'
import type {SeoulBlock} from '../seoul-facades.ts'

// Buildings beside the airport maglev between stops 102 and 106. Plans are
// OpenStreetMap outlines. Cladding, storey rhythm and heights are read from
// the 2019 cab films listed in docs/seoul-maglev.md. No brand is copied.
type P=[x:number,z:number]
type Grid={
  kind:'grid';h:number;floors:number;bay:number;base:number
  /** Window size as a share of the bay and of the storey. */
  open:[number,number];wall:number;pane:number;foot?:number
}
type Bands={kind:'bands';h:number;floors:number;base:number;wall:number;pane:number;share:number}
type Block={plan?:P[];form:Grid|Bands|'airjoy'|'nest'|'plaza'|'gold'|'none';extra?:(d:Pen)=>void;height:number}

const concrete=0xc9c6bf,white=0xe3e4e2
const hash=(...n:number[])=>{
  let v=17
  for(const k of n)v=Math.imul(v^Math.round(k*8),0x45d9f3b)^(v>>>15)
  return (v>>>0)/4294967296
}

class Pen{
  b:Batch;y:number;mode:LightMode
  constructor(b:Batch,y:number,mode:LightMode){this.b=b;this.y=y;this.mode=mode}
  at(p:P,y:number){return new Vector3(p[0],this.y+y,p[1])}
  /** Corners in the order that puts the outside on the right hand. */
  turn(plan:P[]):P[]{
    let area=0
    plan.forEach((p,i)=>{const q=plan[(i+1)%plan.length];area+=p[0]*q[1]-q[0]*p[1]})
    return area>0?plan.slice().reverse():plan
  }
  wall(a:P,z:P,low:number,high:number,color:number,out=0,key='cement'){
    const l=Math.hypot(z[0]-a[0],z[1]-a[1])
    if(l<.05||high-low<.02)return
    const x=-(z[1]-a[1])/l*out,y=(z[0]-a[0])/l*out
    const p:P=[a[0]+x,a[1]+y],q:P=[z[0]+x,z[1]+y]
    this.b.quad(key,this.at(p,low),this.at(q,low),this.at(q,high),this.at(p,high),color,6)
  }
  lid(plan:P[],y:number,color:number,down=false,height?:(i:number)=>number){
    const flat=plan.map(p=>new Vector2(...p))
    for(const f of ShapeUtils.triangulateShape(flat,[])){
      let [i,j,k]=f
      const cross=(plan[j][0]-plan[i][0])*(plan[k][1]-plan[i][1])-(plan[k][0]-plan[i][0])*(plan[j][1]-plan[i][1])
      if(cross>0!==down)[j,k]=[k,j]
      const [a,b,c]=[i,j,k].map(n=>this.at(plan[n],height?height(n):y))
      this.b.quad('cement',a,b,c,c,color,6)
    }
  }
  /** A solid with a flat roof, its walls taken a little below the ground. */
  prism(plan:P[],low:number,high:number,color:number,roof=0x8d908f){
    plan.forEach((p,i)=>this.wall(p,plan[(i+1)%plan.length],low,high,color))
    this.lid(plan,high,roof)
  }
  pane(a:P,z:P,from:number,to:number,low:number,high:number,color:number,seed:number,out=.12){
    const on=(u:number):P=>[a[0]+(z[0]-a[0])*u,a[1]+(z[1]-a[1])*u]
    const lit=this.mode!=='day'&&hash(from,low,seed)<(this.mode==='night'?.34:.22)
    this.wall(on(from),on(to),low,high,lit?0xffdca6:color,out,lit?'light':'paint')
  }
}
const length=(a:P,z:P)=>Math.hypot(z[0]-a[0],z[1]-a[1])

function grid(d:Pen,plan:P[],g:Grid){
  d.prism(plan,-3,g.h,g.wall)
  const storey=(g.h-g.base-1.2)/g.floors
  plan.forEach((a,i)=>{
    const z=plan[(i+1)%plan.length],l=length(a,z),n=Math.floor(l/g.bay)
    if(g.foot!==undefined&&l>2)d.pane(a,z,.03,.97,.5,g.base-.7,g.foot,i)
    if(!n)return
    for(let f=0;f<g.floors;f++)for(let j=0;j<n;j++){
      const low=g.base+storey*(f+(1-g.open[1])*.6),c=(j+.5)/n,w=g.open[0]/n/2
      d.pane(a,z,c-w,c+w,low,low+storey*g.open[1],g.pane,i*31+j)
    }
  })
}
function bands(d:Pen,plan:P[],g:Bands){
  d.prism(plan,-3,g.h,g.wall)
  const storey=(g.h-g.base-.8)/g.floors
  plan.forEach((a,i)=>{
    const z=plan[(i+1)%plan.length]
    if(length(a,z)<.6)return
    for(let f=0;f<g.floors;f++){
      const low=g.base+storey*f+storey*(1-g.share)
      // Long fronts are cut into suites, so that evening light is uneven.
      const n=Math.max(1,Math.round(length(a,z)/9))
      for(let j=0;j<n;j++)d.pane(a,z,j/n,(j+1)/n,low,low+storey*g.share,g.pane,i*31+j)
    }
  })
}
const round=(x:number,z:number,r:number,n=14):P[]=>Array.from({length:n},(_,i)=>{
  const e=-2*Math.PI*i/n
  return [x+r*Math.cos(e),z+r*Math.sin(e)]
})

/** White cargo and shopping block: blue glass towards stop 103 (55582). */
function airjoy(d:Pen,plan:P[]){
  const h=30
  d.prism(plan,-3,h,white,0xb9bcba)
  plan.forEach((a,i)=>{
    const z=plan[(i+1)%plan.length],l=length(a,z)
    if(l<1.5)return
    const north=(z[0]-a[0])/l // outward z component, negative to the north
    if(north<-.25){
      for(let f=0;f<6;f++)d.pane(a,z,0,1,4+f*4.1,7.6+f*4.1,f===5?0x4d6a7c:0x24445e,i*7+f)
      return
    }
    // Panel joints, then a few strip windows and one tall dark pane.
    for(let y=3;y<h;y+=3)d.wall(a,z,y,y+.12,0xb4b8b7,.06)
    if(l<20)return
    if(north>.4){
      d.pane(a,z,.12,.42,9,17.5,0x1a2229,1)
      d.pane(a,z,.08,.5,21.5,24.5,0x59636a,2)
      d.wall(a,z,20.6,21.4,white,.7)
      for(let f=0;f<5;f++)d.pane(a,z,.7,.86,6+f*4.4,7.1+f*4.4,0x2a3238,3+f)
    }else{
      d.pane(a,z,.56,.72,3,25,0x23394c,4)
      for(let f=0;f<6;f++)d.wall(a,z,4+f*4,4.3+f*4,0xf0f1ef,.5)
    }
  })
  d.prism(d.turn(round(-45949,13978,8)),h-1,h+5,0x2b4d66,0xcfd2d1)
}

/** Concrete slab hotel by the sea with its upper storeys pushed towards the
 *  track (55659, 55660 and 55640). */
function nest(d:Pen){
  const o:P=[-48665.9,15693.8],u:P=[.6676,-.7446],v:P=[.7446,.6676]
  const p=(a:number,c:number):P=>[o[0]+u[0]*a+v[0]*c,o[1]+u[1]*a+v[1]*c]
  const box=(a:number,z:number,c:number,e:number)=>d.turn([p(a,c),p(z,c),p(z,e),p(a,e)])
  d.prism(box(7,149,3,17),-3,8,0xaeaca6)
  const lower=box(0,149,0,19),upper=box(1,149,-3,15)
  d.prism(lower,8,24,concrete,0xa5a49f);d.lid(lower,8,0x77756f,true)
  d.prism(upper,24,39,concrete,0xa5a49f);d.lid(upper,24,0x77756f,true)
  // Podium fins on both long sides.
  for(const c of [2.5,17.5])for(let a=9;a<148;a+=2.4){
    const q=p(a,c)
    d.b.block('cement',q[0],d.y+4,q[1],.5,8,1,0xc4c1ba,Math.atan2(-u[1],u[0]))
  }
  // Balcony bays, dark below and blue above, broken by blank panels.
  const blank=(a:number)=>a>36&&a<44||a>92&&a<100
  for(const [face,low,colour] of [[0,8,0x2d2c2a],[-3,24,0x3b5a80]] as const)for(let f=0;f<4;f++){
    const y=low+1.1+f*3.65
    for(let a=10;a<142;a+=4.1)if(!blank(a))
      d.pane(p(a+3.6,face),p(a,face),0,1,y,y+2.7,colour,a+f)
    const back=face?15:19
    for(let a=10;a<142;a+=4.1)if(!blank(a))d.pane(p(a,back),p(a+3.6,back),0,1,y,y+2.7,colour,a+f+7)
    for(const [from,to] of [[9,36],[44,92],[100,142]]){
      const m=p((from+to)/2,face-.35)
      d.b.block('cement',m[0],d.y+y-.25,m[1],to-from,.3,.9,0xd6d3cb,Math.atan2(-u[1],u[0]))
    }
  }
  for(let f=0;f<4;f++){
    d.pane(p(0,9.6),p(0,11),0,1,10.2+f*3.6,12+f*3.6,0x20262b,f)
    d.pane(p(1,5.6),p(1,7),0,1,26+f*3.4,27.8+f*3.4,0x20262b,f+9)
  }
}

/** Shopping plaza beside the arch: a folded pale roof over dark glazing on a
 *  stone base (55588, 55590 and 55704). */
function plaza(d:Pen){
  const base:P[]=d.turn([[-46022,14231],[-46027,14278],[-46024,14291],[-45985,14306],[-45957,14328],[-45934,14331],
    [-45907,14314],[-45900,14293],[-45931,14266],[-45949,14236]])
  d.prism(base,-3,13,0xcfc6b8,0xa8a49c)
  const eaves:[number,number,number][]=[[-46026,14267.5,24],[-46027.3,14278.4,24.5],[-46029.2,14295.4,27],[-45985.1,14311.9,29],
    [-45956.2,14334.9,30],[-45932.4,14337.5,28],[-45903.2,14318.1,23.5],[-45895.1,14292.2,21.5],[-45927.4,14263.1,21],
    [-45945.7,14232.4,21],[-45995,14235,22.5]]
  const mid:P=[-45965,14285]
  // The glazing follows the eaves, which climb towards the sea.
  const glass=base.map(([x,z])=>[mid[0]+(x-mid[0])*.93,mid[1]+(z-mid[1])*.93] as P)
  const under=(p:P)=>eaves.reduce((m,e)=>{
    const l=length(p,[e[0],e[1]])
    return l<m[0]?[l,e[2]]:m
  },[Infinity,0])[1]-.4
  glass.forEach((a,i)=>{
    const z=glass[(i+1)%glass.length]
    d.b.quad('paint',d.at(a,13),d.at(z,13),d.at(z,under(z)),d.at(a,under(a)),0x2a3b46)
    const n=Math.round(length(a,z)/6)
    if(d.mode!=='day')for(let j=0;j<n;j++)if(hash(i,j,3)<.5)d.pane(a,z,(j+.1)/n,(j+.9)/n,14.5,18,0x4a4d48,i*9+j)
  })
  base.forEach((a,i)=>{
    const z=base[(i+1)%base.length],n=Math.floor(length(a,z)/3.4)
    for(let j=0;j<n;j++)d.pane(a,z,(j+.18)/n,(j+.82)/n,2.2,9.4,0x3a3d3f,i*13+j)
  })
  // Eleven folds up to two peaks, with a dark fascia and soffit.
  const peaks:[number,number,number][]=[[-45940,14278,32],[-45984,14282,33]]
  const vec=(p:[number,number,number],drop=0)=>d.at([p[0],p[1]],p[2]-drop)
  const near=eaves.map(e=>length([e[0],e[1]],[peaks[0][0],peaks[0][1]])<length([e[0],e[1]],[peaks[1][0],peaks[1][1]])?0:1)
  const tones=[0xd8d1c1,0xc9c2b1,0xd2cbbb]
  const up=(a:Vector3,b:Vector3,c:Vector3,color:number)=>{
    const flip=(b.x-a.x)*(c.z-a.z)-(b.z-a.z)*(c.x-a.x)>0
    d.b.quad('cement',a,flip?c:b,flip?b:c,flip?b:c,color,6)
  }
  eaves.forEach((e,i)=>{
    const j=(i+1)%eaves.length,o=eaves[j]
    up(vec(e),vec(o),vec(peaks[near[i]]),tones[i%3])
    if(near[i]!==near[j])up(vec(o),vec(peaks[0]),vec(peaks[1]),tones[(i+1)%3])
    d.b.quad('cement',vec(e,1),vec(o,1),vec(o),vec(e),0x6d6a63,6)
    d.b.quad('cement',vec(o,1),vec(e,1),vec(e),vec(o),0x6d6a63,6)
  })
  d.lid(eaves.map(e=>[e[0],e[1]] as P),0,0x4a4843,true,i=>eaves[i][2]-1)
}
const gold=(d:Pen,plan:P[])=>{
  d.prism(plan,-3,16,0xd49a2b,0xb58a3a)
  plan.forEach((a,i)=>{for(let y=2;y<16;y+=2)d.wall(a,plan[(i+1)%plan.length],y,y+.1,0xb07d1d,.06)})
}

const pale=(h:number,floors:number):Grid=>({kind:'grid',h,floors,bay:4,base:5,open:[.62,.55],wall:0xcfd0cd,pane:0x46606b,foot:0x33434c})
const blocks:Record<string,Block>={
  '-48595,15657':{form:'nest',height:39},
  '-45999,14254':{form:'plaza',height:21},
  '-45929,14281':{form:'none',height:9},
  '-45977,14400':{form:'gold',height:16,plan:[[-46007.9,14423.5],[-45986.8,14434.9],[-45980.6,14440.2],[-45945.3,14375],[-45973.4,14359.9]]},
  '-45937,14012':{form:'airjoy',height:30,plan:[[-45976.7,13998.2],[-45968.9,13984.8],[-45957.9,13969.8],[-45952.9,13967.5],[-45947,13967.1],
    [-45941.2,13968.5],[-45930.4,13977.9],[-45919.4,13978.8],[-45902.3,13991.1],[-45888.5,14007.7],[-45916.9,14064.3],[-45990,14023.8]]},
  '-45780,14092':{form:{kind:'grid',h:40,floors:11,bay:4.1,base:4.4,open:[.66,.58],wall:0xd3cec5,pane:0x3f5a55,foot:0x3a4446},height:40,
    plan:[[-45779.3,14054.6],[-45789.4,14053],[-45797.6,14059],[-45822.5,14107.7],[-45804.3,14117.1],[-45793,14098],[-45777.7,14096.6],[-45760,14086.2],[-45746.8,14092.9],[-45741,14074.1]],
    extra:d=>{
      // Blue glazed drum on the corner by the road, under a thin round cap.
      const drum=d.turn(round(-45790.5,14059.5,7.6))
      drum.forEach((a,i)=>{for(let f=0;f<11;f++)d.pane(a,drum[(i+1)%14],0,1,4.4+f*3.2,7.4+f*3.2,0x2f5478,i+f*3,0)})
      d.prism(drum.map(([x,z])=>[x,z]),39,43,0xc9c5bd)
      d.prism(d.turn(round(-45790.5,14059.5,9)),43,43.6,0xd9d6cf)
    }},
  '-45806,14169':{form:{kind:'grid',h:31,floors:8,bay:3.1,base:5,open:[.5,.72],wall:0xd9d9d6,pane:0x4a5c64,foot:0x2f6a5c},height:31,
    plan:[[-45793.8,14196.2],[-45785.1,14179.2],[-45808.3,14168.8],[-45799.5,14152.5],[-45818.8,14141.9],[-45835.8,14175.5]],
    extra:d=>{
      // Green glazing on the corner by the guideway, below a raised screen.
      const corner:P=[-45835.8,14175.5],north:P=[-45833.4,14170.8],south:P=[-45828.5,14179]
      for(const [a,z] of [[north,corner],[corner,south]] as const)for(const [p,q] of [[a,z],[z,a]])
        for(let f=0;f<9;f++)d.pane(p,q,0,1,1+f*3.2,4+f*3.2,0x2c6f63,f,.35)
      const screen=d.turn([[-45836.6,14175.6],[-45819.2,14141.2],[-45816,14143],[-45833.4,14177]])
      d.prism(screen,29.8,33.4,0xe6e6e3,0xb9bab7)
    }},
  '-45694,14106':{form:pale(38,11),height:38,plan:[[-45715,14081.7],[-45666.7,14082.1],[-45667.1,14130.8],[-45720.7,14130.4],[-45720.6,14116.1],[-45715.3,14116.1]]},
  '-45630,14120':{form:pale(38,11),height:38,plan:[[-45659.6,14080.3],[-45660.4,14102],[-45618.2,14103.6],[-45620.3,14159.4],[-45600.5,14160.1],[-45598.1,14095.6],[-45603.4,14085.7],[-45624.5,14084.9]]},
  '-45528,14125':{form:pale(36,10),height:36,plan:[[-45563.1,14164],[-45562.4,14110.3],[-45564.2,14101.5],[-45546.9,14085],[-45538.7,14088.5],[-45490.8,14089.6],[-45491.3,14110.6],[-45525.5,14109.9],[-45536.7,14130.9],[-45543.8,14127.1],[-45544.3,14164.3]]},
  '-45451,14087':{form:{kind:'bands',h:30,floors:8,base:4,wall:0x555d63,pane:0x24384a,share:.7},height:30,plan:[[-45486,14082.9],[-45480.5,14106.5],[-45415.7,14091.4],[-45421.2,14067.8]]},
  // The outline in the common data repeats the east tower.
  '-46012,13922':{form:'none',height:6},
  '-46011,13920':{form:{kind:'bands',h:39,floors:10,base:5,wall:0x3d4a55,pane:0x1d3346,share:.72},height:39},
  '-46136,13995':{form:{kind:'bands',h:51,floors:11,base:6,wall:0x3d4a55,pane:0x1d3346,share:.72},height:51},
  '-45654,13824':{form:{kind:'bands',h:32,floors:8,base:4,wall:0xb4bcc0,pane:0x2c5773,share:.62},height:32},
  '-45671,13940':{form:{kind:'bands',h:32,floors:8,base:4,wall:0xb4bcc0,pane:0x2f5f6e,share:.62},height:32,
    extra:d=>d.prism(d.turn(round(-45656,13918,6)),-3,38,0xc3c7c7,0xd2d5d4)},
  // Hotel Paradise, whose outline is missing from the common data.
  '-46204,14246':{form:{kind:'grid',h:29,floors:7,bay:4.4,base:4,open:[.55,.62],wall:0xbdb09c,pane:0x2f383d,foot:0x3a3f40},height:29,
    plan:[[-46303.3,14274.3],[-46303,14294.4],[-46186.4,14294.6],[-46174.2,14300.8],[-46157.5,14327.6],[-46115.6,14403.3],[-46099.4,14393.8],[-46145.1,14320.4],
      [-46158,14291.8],[-46159.6,14275.6],[-46137.2,14233.1],[-46154.4,14226.2],[-46176.2,14267.5],[-46188.4,14274.9]]},
  // Convention centre: low stone halls behind the plaza.
  '-46101,14168':{form:{kind:'grid',h:15,floors:2,bay:9,base:3,open:[.4,.6],wall:0xc9bfae,pane:0x39434a},height:15,
    plan:[[-46191.4,14165.6],[-46182.9,14170.2],[-46191,14185.1],[-46149.6,14207.4],[-46125.3,14162.6],[-46108,14171.9],[-46133.9,14219.6],[-46105.1,14238.2],
      [-46071.5,14217.2],[-46071.8,14205.4],[-46029.4,14204.2],[-46031,14151.2],[-46040.3,14151.5],[-46041,14129.3],[-46117.2,14127.9],[-46133.8,14123.9],[-46164.3,14115.5]]}
}
const lookup=(row:SeoulBlock)=>row[0]<-45400&&row[0]>-48700?blocks[row[0]+','+row[1]]:undefined

/** Corrects the height that the far view and the roof queries use. */
export function maglevRow(row:SeoulBlock):SeoulBlock{
  const block=lookup(row)
  if(!block)return row
  const copy=[...row] as SeoulBlock
  copy[5]=block.height
  return copy
}
export const maglevBlocks=Object.keys(blocks)

/** Draws a named building and reports whether the common one is replaced. */
export function maglevTown(b:Batch,row:SeoulBlock,ground:number,mode:LightMode){
  const block=lookup(row)
  if(!block)return false
  const d=new Pen(b,ground,mode),{form}=block,[x,z,,,,,,,,ring]=row
  const plan=d.turn(block.plan??(ring?Array.from({length:ring.length/2},(_,i)=>[x+ring[2*i],z+ring[2*i+1]] as P):[]))
  if(form==='nest')nest(d)
  else if(form==='plaza')plaza(d)
  else if(form==='gold')gold(d,plan)
  else if(form==='airjoy')airjoy(d,plan)
  else if(form!=='none'&&plan.length)form.kind==='grid'?grid(d,plan,form):bands(d,plan,form)
  block.extra?.(d)
  return true
}
