// Seoul Metro 6000 series. The body proportions and lamp positions are
// estimates from 6025 and 6021, not a survey of the simulated 617 set.
// https://www.songjs.com/photo_04/717023
// https://commons.wikimedia.org/wiki/File:운행종료_후_기지로_입고되는_서울도시철도_6호선_6000호대_621편성.JPG
// Service number / destination, and painted passenger doors:
// https://2427junction.com/koreareportsi.html (9401koreasinnae.jpg)
import type {TrainSpec} from '../fleet'
import type {CarSpace} from '../shell'
import {alloy,chrome,clamp,darkGlyph,flatAt,gel,ink,led,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V} from '../geometry.ts'
import {placard} from '../printing.ts'

const mask=0x141922,seal=0x0d1116,orange=0xe18b48,ivory=0xf8f5ea
const belt=[[-.163,-.021,orange],[-.021,.021,ivory],[.021,.163,orange]]

// Continue through the two sliding leaves using their inherited slide vector.
// The shallow pressed ribs above and below the windows stop at each jamb.
export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const s=Math.sign(x),b=f.floor,S=sideAt(x+s*.003)
  for(const [lo,hi,col] of belt)m.sheet(paint,col,S,z0,b+.447+lo,z1,b+.447+hi)
  if(m.distant||Math.abs(x)<f.width/2-.001||z1-z0<1.95)return
  const rib=sideAt(x+s*.011)
  for(const h of [-.125,.045,.215,1.985,2.202]){
    const y=b+h
    m.quad(trim,0x757b7f,S(z0,y-.013),S(z1,y-.013),rib(z1,y-.006),rib(z0,y-.006))
    m.sheet(alloy,0xd4dbdd,rib,z0,y-.006,z1,y+.006)
    m.quad(chrome,0xe2e5e2,rib(z0,y+.006),rib(z1,y+.006),S(z1,y+.013),S(z0,y+.013))
  }
}

type Bound=number|((x:number)=>number)
const at=(a:Bound,x:number)=>typeof a==='number'?a:a(x)

// Front elevations use the observer's left and right. The leading cab looks
// down -Z; the rear end is rotated once by buildCoach.
export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,b=f.floor,base=b-.225,z=-f.length/2,steps=m.detailed?48:32
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const S=(depth=0):Surface=>(x,y)=>{
    const q=Math.abs(x)/h,t=clamp((q-.806)/.194)
    const turn=.066*q*q+.228*(1-Math.sqrt(1-t*t))
    return [-x,y,z+.111+turn+.062*clamp((y-b)/2.6)**2-depth]
  }
  const panel=(style:Finish,col:number,left:number,right:number,lo:Bound,hi:Bound,d=0,n=steps)=>{
    const p=S(d)
    m.patch(style,col,(u,v)=>{
      const x=mix(left,right,u)
      return p(x,mix(at(lo,x),at(hi,x),v))
    },n,2)
  }
  const sill=(x:number)=>b+.792+.068*clamp((Math.abs(x)-1.39)/.125)**3
  const top=(x:number)=>cap(x)-.127-.043*clamp((Math.abs(x)-1.36)/.15)**2
  const head=b+2.011,edge=h-.042
  panel(alloy,f.body,-h,h,base,sill)
  panel(alloy,f.body,-edge,edge,top,cap)
  panel(paint,mask,-edge,edge,head,top)
  panel(rubber,seal,-edge,edge,x=>top(x)-.047,top,.005)
  panel(rubber,seal,-edge,edge,sill,x=>sill(x)+.048)
  panel(trim,0x38454a,-edge,edge,head-.025,head+.004,.004)
  panel(pane,0x142330,-edge,edge,x=>sill(x)+.048,head-.022)
  panel(alloy,0xb5bec5,-h,h,base,base+.038,.008)
  for(const s of sides){
    panel(alloy,f.body,s*edge,s*h,sill,cap,0,6)
    panel(rubber,seal,s*(edge-.023),s*edge,sill,top,.007,3)
    m.patch(alloy,f.body,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [s*h,y,mix(S()(h,y)[2],g.front,u)]
    },1,4)
    stripe(m,f,s*h,S()(h,b+.447)[2],g.front)
  }
  m.patch(alloy,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI),y=cap(x)
    return [-x,y,mix(S()(x,y)[2],g.front,v)]
  },steps,1)
  m.patch(trim,0x535963,(u,v)=>{
    const x=mix(-h,h,u)
    return [-x,base,mix(S()(x,base)[2],g.front,v)]
  },steps,1)

  // Left stripe ends at the lamp. The right stripe fans around the drawbar
  // cut-out and meets the straight section with a horizontal tangent.
  const waist=(x:number,off:number)=>b+.307+off+.14*clamp((Math.abs(x)-1.25)/.31)**2
  for(const [lo,hi,color] of belt){
    for(const [l,r] of [[-h,-.689],[.55,h]]){
      panel(paint,color,l,r,x=>waist(x,lo),x=>waist(x,hi),.009,18)
    }
    m.patch(paint,color,(u,v)=>{
      const t=1-u,off=mix(lo,hi,v)
      return S(.009)(.55-(.773+off*1.99)*t,base+.038+(.494+off)*(1-t*t))
    },22,1)
  }
  // Two vertical gaskets border the inset emergency door on the right.
  const doorL=.635,doorR=1.258
  for(const x of [doorL,doorR]){
    panel(rubber,seal,x-.028,x+.028,sill,top,.012,2)
    panel(trim,0x444c51,x-.018,x-.011,sill,top,.014,1)
    panel(trim,0x4b5055,x-.005,x+.005,base+.103,sill,.014,1)
  }
  panel(trim,0x494e53,doorL,doorR,base+.099,base+.111,.014,9)
  panel(alloy,0xd5dbde,doorL,doorR,base+.091,base+.099,.015,9)
  panel(trim,0x484e54,-1.284,-1.276,base,sill,.004,1)

  function sign(rect:Rect,x:number,y:number,width:number,height:number){
    const [u,v,w,k]=rect,p=S(.016),n=8
    panel(rubber,seal,x-width/2-.019,x+width/2+.019,y-height/2-.014,y+height/2+.014,.011,n)
    for(let j=0;j<n;j++){
      const a=x-width/2+j*width/n,r=a+width/n
      m.card(ink,[u+w*j/n,v,w/n,k],p(a,y+height/2),p(r,y+height/2),p(r,y-height/2),p(a,y-height/2))
    }
  }
  sign(placard.destination,.037,head+.19,.874,.237)
  sign(placard.service,-.802,head+.18,.412,.186)
  m.sticker(darkGlyph,placard.operator,S(.017),.012,b+.623,.706,.215)
  // The blade is parked above the lower gasket. Its spindle and crank are
  // outside the car; no opaque backing plate crosses the driver's eye line.
  const p=S(.053),pivot=p(-.721,b+.665)
  m.rod(trim,0x232627,S(.004)(-.721,b+.665),pivot,.036,12)
  m.rod(chrome,0xb9bbbc,pivot,S(.061)(-.721,b+.665),.013,8)
  m.tube(trim,0x15191b,[pivot,p(-.542,b+.795),p(-.207,b+1.014),p(-.097,b+1.033)],.014,7)
  m.tube(rubber,0x101316,[p(-.636,b+1.019),p(-.291,b+1.035),p(.068,b+1.034),p(.318,b+1.021)],.013,7)
  m.tube(trim,0x303438,[p(-.433,b+1.037),p(-.283,b+1.057),p(.088,b+1.055),p(.168,b+1.033)],.008,6)
  for(const s of sides)lamp(m,S,s,b+.308,rear)
  number(m,S(.013),b-.036,rear)
  apron(m,f)
}

function lamp(m:CoachMesh,S:(d:number)=>Surface,s:number,y:number,rear:boolean){
  const x=s*.941
  m.round(rubber,seal,S(.023),x,y,.535,.276,.042)
  m.ring(alloy,0xb8bdba,S(.025),x,y,.527,.269,.039,.023,S(.064))
  m.ring(chrome,0xd0d3d0,S(.064),x,y,.481,.223,.018,.012,S(.037))
  m.round(trim,0x363e41,S(.036),x,y,.459,.201,.02)
  for(const k of sides){
    const u=x+s*k*.113,red=k>0,on=red===rear
    m.round(rubber,0x141b23,S(.042),u,y,.204,.174,.032)
    m.rod(chrome,0x959b99,S(.044)(u,y),S(.057)(u,y),.079,14,.072)
    m.rod(gel,red?0x521824:0x858a82,S(.057)(u,y),S(.059)(u,y),.066,16)
    m.rod(on?led:trim,on?(red?0xfe1826:0xfff8da):red?0x35101a:0x555c62,
      S(.059)(u,y),S(.062)(u,y),red?.043:.054,14)
    if(on)m.sticker(pane,[red?4:2,0,1,1],S(.076),u,y,.414,.328)
    if(m.detailed){
      m.round(alloy,0x93999a,S(.033),u,y+.14,.084,.018,.005,2)
      for(const q of sides)m.rod(trim,0x5a5e60,S(.052)(x+k*.248,y+q*.101),S(.065)(x+k*.248,y+q*.101),.0065,6)
    }
  }
}

// Black raised car numerals on the stainless panel under the left lamp.
// https://namu.moe/w/서울교통공사/차량번호 — 617 carries 6017 and 6117.
function number(m:CoachMesh,p:Surface,y:number,rear:boolean){
  const stroke=(x:number,points:number[][])=>m.tube(rubber,0x141c28,
    points.map(([a,v])=>p(x+a,y+v)),.009,6)
  const seven=(x:number)=>stroke(x,[[-.046,.052],[.042,.052],[.009,.009],[-.014,-.055]])
  stroke(-1.124,[[.035,.046],[.012,.056],[-.022,.051],[-.043,.017],[-.042,-.026],[-.029,-.049],
    [.007,-.054],[.034,-.04],[.041,-.013],[.027,.009],[-.012,.013],[-.041,-.006]])
  const one=(x:number)=>stroke(x,[[-.029,.031],[.003,.053],[.003,-.055]])
  if(rear)one(-1.003)
  else m.tube(rubber,0x141c28,Array.from({length:14},(_,j)=>p(-1.003+.043*Math.cos(j*Math.PI/7),
    y+.054*Math.sin(j*Math.PI/7))),.009,6,true)
  one(-.887)
  seven(-.778)
}

function apron(m:CoachMesh,f:TrainSpec){
  const z=-f.length/2,top=f.floor-.226,y=top-.112,steel=0xb2bcc1
  // Bent lower return and the deep U cut for the coupler.
  const row=(s:number,h:number,inside:number,setback:number,width:number):V[]=>[
    [s*inside,h,z+setback],[s*(width-.203),h,z+setback+.042],
    [s*width,h,z+setback+.19],[s*width,h,z+.885]
  ]
  const low=.165,edge=.475
  for(const s of sides){
    const a=row(s,top,.63,.137,1.505),v=row(s,edge+.047,.549,.188,1.441)
    const w=row(s,edge,.504,.194,1.431),d=row(s,low,.504,.229,1.388)
    m.loft(alloy,steel,a,v);m.loft(alloy,steel,v,w);m.loft(alloy,steel,w,d)
    m.loft(trim,0x667078,d,d.map(([x,h,t])=>[x,h-.019,t+.012]))
    m.quad(alloy,steel,w[0],[0,edge,z+.19],[0,low,z+.225],d[0])
    m.quad(trim,0x667078,d[0],[0,low,z+.225],[0,low-.019,z+.237],[s*.504,low-.019,z+.241])
    const lip=[a[0],v[0],w[0],[0,edge,z+.19] as V]
    m.loft(trim,0x54595b,lip,lip.map(([x,h,t])=>[x,h,t+.072]))
    const x=s*.921
    m.round(rubber,0x15191b,flatAt(z+.136),x,top-.065,.196,.127,.026,3)
    m.rod(trim,0x383e40,[x,top-.067,z+.14],[x,top-.067,z+.113],.049,8,.042)
    m.box(trim,0x383d40,[s*.321,y-.137,z+.298],[.452,.053,.087])
    m.tube(rubber,0x141719,[[s*.235,y+.068,z+.18],[s*.287,y-.167,z+.198],
      [s*.396,y-.226,z+.212],[s*.485,y-.189,z+.224],[s*.501,y+.03,z+.266]],.021,6)
  }
  m.box(trim,0x24292c,[0,y-.144,z+.485],[1.37,.573,.226])
  m.box(rubber,0x16191b,[0,edge-.018,z+.32],[1.086,.062,.219])
  m.box(trim,0x303536,[0,y,z+.135],[.417,.266,.508])
  m.housing(trim,0x575751,[0,y,z-.103],[.362,.26,.131],.024)
  const front=flatAt(z-.173)
  m.round(rubber,0x111517,front,0,y,.284,.197,.016)
  m.ring(alloy,0x84837a,front,0,y,.333,.231,.022,.021,flatAt(z-.183))
  m.rod(trim,0x929289,[-.055,y,z-.178],[.011,y,z-.278],.071,10,.044)
  m.rod(rubber,seal,[.011,y,z-.278],[.015,y,z-.28],.028,10)
  m.box(trim,0x676962,[.08,y-.019,z-.187],[.071,.103,.061])
}
