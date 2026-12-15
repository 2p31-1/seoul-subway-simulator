import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {
  type CoachMesh,type Surface,type Finish,type V,type Rect,
  alloy,chrome,gel,glyph,ink,led,light,mix,paint,pane,rubber,sideAt,sides,trim,flatAt
} from '../geometry.ts'
import {placard} from '../printing.ts'

// Second batch, set 762. No image textures are taken from the photographs.
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_7000-Series.jpg — 7062, nose and front skirt.
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_class_7000.jpg — 7136, tail lamps, side stripe and glass.
// https://commons.wikimedia.org/wiki/File:Seoul-Metropolitan-Rapid-Transit-7-JangAm-station-platform.jpg — door reveals.
// Front coordinates are as seen from outside. Dimensions are proportional
// estimates using the 3.12 m bodyshell, not manufacturer measurements.
const olive=0x59652c,silver=0xd9d8cc,seal=0x191e21,graphite=0x343b3d
const waist=.47,halfStripe=.17,line=.018
const finish:Finish=[.335,.48,.064,2]
const pilot:Finish=[.39,.24,.28,2]

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const q=sideAt(x+Math.sign(x)*.0035),h=f.floor+waist
  m.sheet(paint,olive,q,z0,h-halfStripe,z1,h-line)
  m.sheet(alloy,silver,q,z0,h-line,z1,h+line)
  m.sheet(paint,olive,q,z0,h+line,z1,h+halfStripe)
  // The door pockets slide behind the stainless skin. Only the fixed
  // panels carry the two shallow pressed seams.
  if(Math.abs(x)>f.width/2-.01&&m.detailed){
    for(const y of [f.floor+.062,f.floor+.717]){
      m.sheet(trim,0x9fa4a0,q,z0,y,z1,y+.006)
      m.sheet(chrome,0xe4e5df,q,z0,y+.006,z1,y+.011)
    }
  }
}

// The centre of the pilot is continuous beneath a tapered well. The
// head, latch and jumper blocks project through it, not through its lip.
function gear(m:CoachMesh,f:TrainSpec){
  const z=-f.length/2,h=f.floor-.225,y=h-.086
  const front=(x:number,t:number):V=>[x,t,z+.274+.138*(x/1.4)**4+.054*(h-t)]
  const plate=(a:number,b:number,bottom:number,upper:(x:number)=>number)=>{
    m.patch(pilot,0xd5d6cc,(u,v)=>{
      const x=mix(a,b,u)
      return front(x,mix(bottom,upper(Math.abs(x)),v))
    },m.detailed?10:4,2)
  }
  const bottom=.202,lip=.504
  plate(-.519,.519,bottom,()=>lip)
  for(const s of sides){
    plate(s*.519,s*.641,bottom,x=>mix(lip,h-.022,(x-.519)/.122))
    plate(s*.641,s*1.39,bottom,()=>h-.022)
    const turn=(u:number,v:number):V=>{
      const t=mix(bottom,h-.022,v),x=1.39+u*(.026+.046*v),p=front(s*x,t)
      p[2]+=.44*u
      return p
    }
    m.patch(pilot,0xa3a9a9,turn,3,2)
    const block=front(s*.978,h-.102)
    m.housing(rubber,0x191b1f,block,[.196,.206,.037],.024)
    m.box(trim,graphite,[block[0],block[1]+.02,block[2]-.03],[.105,.117,.037])
    m.rod(alloy,0x717370,[block[0],block[1],block[2]-.045],[block[0],block[1],block[2]-.062],.026,8)
    const recess=[front(s*.519,lip),front(s*.641,h-.022),front(s*1.39,h-.022)]
    m.loft(trim,0x454942,recess,recess.map(([x,t,p]):V=>[x,t,p+.128]))
  }
  m.box(trim,0x10151a,[0,h-.21,z+.59],[2.75,.615,.19])
  m.box(rubber,0x151718,[0,y,z+.318],[1.09,.301,.23])
  m.box(trim,0x5d605f,[0,y,z+.028],[.447,.261,.397])
  m.housing(alloy,0xa4a69e,[0,y,z-.123],[.43,.301,.096],.022)
  m.round(rubber,0x111517,flatAt(z-.172),0,y,.361,.215,.012)
  m.ring(trim,0x939489,flatAt(z-.175),0,y,.396,.246,.019,.019)
  m.rod(trim,0x64625a,[-.096,y,z-.155],[.014,y-.004,z-.28],.073,8,.046)
  m.box(trim,0x565854,[.102,y-.011,z-.193],[.085,.116,.089])
  m.rod(rubber,seal,[.013,y-.004,z-.28],[.013,y-.004,z-.284],.024,10)
  m.box(trim,0x383c3c,[0,y-.177,z-.012],[.404,.068,.132])
  if(!m.detailed)return
  for(const s of sides){
    for(const j of sides){
      m.rod(alloy,0x797b72,[s*.183,y+j*.106,z-.174],[s*.183,y+j*.106,z-.19],.011,6)
    }
    m.housing(trim,0x5b605c,[s*.438,y-.021,z+.183],[.111,.206,.104],.013)
    for(let i=0;i<4;i++)m.box(rubber,seal,[s*.438,y+.024-i*.026,z+.125],[.064,.012,.019])
    m.tube(rubber,0x242729,[[s*.24,y-.01,z+.034],[s*.312,y-.17,z+.026],
      [s*.48,y-.171,z+.107],[s*.544,y-.129,z+.211],[s*.56,y+.01,z+.231]],.017)
  }
}

type Skin=(depth?:number)=>Surface
function headlights(m:CoachMesh,surface:Skin,s:number,y:number,rear:boolean){
  const cx=s*.902
  // Each opening is on a slightly different tangent of the rounded nose.
  // The inner square well is the headlight and the outer round lamp is red.
  const origin=surface(.044)(cx,y)
  const S=(d:number):Surface=>(x,t)=>[-x,t,origin[2]+(x-cx)*s*.088-d]
  m.round(rubber,seal,S(-.017),cx,y,.546,.298,.048)
  m.ring(trim,0x787e7b,S(-.02),cx,y,.54,.29,.042,.013,S(.015))
  m.ring(alloy,0xd7d5cd,S(.015),cx,y,.514,.264,.034,.027,S(.008))
  m.round(trim,graphite,S(.003),cx,y,.462,.212,.023)
  m.ring(chrome,silver,S(.009),cx,y,.466,.217,.018,.008)
  const inner=cx-s*.107,outer=cx+s*.107
  m.round(rubber,0x181e20,S(.007),outer,y,.183,.17,.024)
  const axis=(d:number)=>S(d)(outer,y)
  m.rod(trim,0x282122,axis(.009),axis(.017),.076,16)
  m.rod(rear?led:gel,rear?0xe10613:0x3f1117,axis(.017),axis(.023),.061,16)
  m.round(chrome,0xb5b1a3,S(.012),inner,y,.186,.158,.037)
  m.round(rear?gel:light,rear?0x585452:0xffd48d,S(.014),inner,y,.157,.128,.029)
  if(!rear)m.round(led,0xffe9bd,S(.016),inner,y,.126,.067,.023)
  if(!m.detailed)return
  for(const i of [-1,0,1]){
    m.sheet(chrome,rear?0x7d776c:0xfcd8a5,S(.018),inner-.064,y+i*.028,inner+.064,y+i*.028+.003)
  }
  for(const j of sides){
    for(const o of sides)m.rod(trim,0x4f5454,S(.014)(cx+j*.221,y+o*.119),S(.019)(cx+j*.221,y+o*.119),.005,6)
    m.sheet(trim,0xb8b7ae,S(.013),cx-.109,y+j*.132,cx+.109,y+j*.148)
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const b=f.floor,h=g.half,base=b-.225
  const cap=(x:number)=>f.height-(f.height-g.eave)*(.75*(x/h)**2+.25*(x/h)**8)
  const skin:Skin=(depth=0)=>(x,y)=>{
    const q=Math.abs(x)/h
    const z=-f.length/2+.142+.081*q*q+.058*q**6+.094*q**24+.072*((y-b)/2)**2
    return [-x,y,z-depth]
  }
  type Height=number|((x:number)=>number)
  const band=(mat:Finish,color:number,l:number,r:number,low:Height,high:Height,d=0,n=18,rows=1)=>{
    const p=skin(d)
    m.patch(mat,color,(u,v)=>{
      const x=mix(l,r,u)
      return p(x,mix(typeof low==='number'?low:low(x),typeof high==='number'?high:high(x),v))
    },m.detailed?n:Math.max(1,Math.ceil(n/2)),rows)
  }
  const sill=b+.94
  const head=(x:number)=>cap(x)-.143
  const crown=(x:number)=>cap(x)-.039
  const notch=(x:number)=>base+.088*Math.sqrt(Math.max(0,1-(Math.max(0,Math.abs(x)-.277)/.081)**2))
  band(finish,f.body,-h,h,notch,sill,0,72,4)
  band(trim,0x787e80,-h,h,b-.088,b-.078,.005,64)
  band(finish,f.body,-h,h,head,cap,0,64,3)
  band(chrome,0xdedfd9,-h,h,crown,x=>crown(x)+.016,.004,54)
  // Four pieces of glass including the wraparound quarter lights. The
  // right-hand escape door follows its own joint down to the bottom seam.
  const joints=[-h,-1.302,.534,1.193,h]
  for(let i=1;i<joints.length;i++){
    const l=joints[i-1],r=joints[i],ql=i===1?.051:.024,qr=i===4?.051:.024
    const left=l+ql,right=r-qr
    const radius=i===1||i===4?.069:.019
    const arc=(x:number)=>{
      const dx=Math.max(0,radius-Math.min(x-left,right-x))
      return radius-Math.sqrt(Math.max(0,radius**2-dx**2))
    }
    const bottom=(x:number)=>sill+.032+arc(x),top=(x:number)=>head(x)-.036-arc(x)
    band(rubber,seal,l,left,sill,head,.003,3,5)
    band(rubber,seal,right,r,sill,head,.003,3,5)
    band(rubber,seal,left,right,sill,bottom,.003)
    band(rubber,seal,left,right,top,head,.003)
    band(pane,0x243138,left,right,bottom,top,0,i===2?32:18,8)
    if(i===3||i===4){
      band(trim,0x242628,l-.006,l+.006,b-.078,head,.012,1,10)
      band(chrome,silver,l+.007,l+.01,b-.078,sill,.012,1,6)
    }
  }
  for(const s of sides){
    const edge=s*h
    m.patch(finish,f.body,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [-edge,y,mix(skin()(edge,y)[2],g.front,u)]
    },1,10)
  }
  m.patch(finish,f.body,(u,v)=>{
    const a=(u-.5)*Math.PI,x=h*Math.sin(a),y=cap(x)
    const roof=g.eave+(f.height-g.eave)*Math.pow(Math.max(0,Math.cos(a)),.58)
    return [-x,mix(y,roof,v),mix(skin()(x,y)[2],g.front,v)]
  },m.detailed?32:14,4)
  m.patch(trim,graphite,(u,v)=>{
    const x=mix(-h,h,u),y=notch(x)
    return [-x,y,mix(skin()(x,y)[2],g.front,v)]
  },58,1)

  // Olive bands with a narrow unpainted centre. The right-hand pair
  // sweeps out of the bottom seam and levels off under the escape door.
  const centre=(x:number)=>b+waist-.117+.117*(Math.abs(x)/h)**10
  for(const [lo,hi,mat,c] of [[-halfStripe,-line,paint,olive],[-line,line,alloy,silver],[line,halfStripe,paint,olive]] as const){
    band(mat,c,-h,-.534,x=>centre(x)+lo,x=>centre(x)+hi,.007,32)
    const path=(offset:number,u:number)=>{
      // The stripes leave the lower cut line diagonally, then become
      // horizontal at the tangent to the marker-light housing.
      const rise=1-(1-u)**2
      const height=centre(.61)+offset-(b-.078)
      return skin(.007)(.61-(.79+offset*2.08)*(1-u),b-.078+height*rise)
    }
    m.patch(mat,c,(u,v)=>path(mix(lo,hi,v),u),m.detailed?30:16,2)
    band(mat,c,.61,h,x=>centre(x)+lo,x=>centre(x)+hi,.007,30)
    for(const s of sides){
      m.patch(mat,c,(u,v)=>{
        const y=b+waist+mix(lo,hi,v)
        return [-s*(h+.0035),y,mix(skin()(h,y)[2],g.front,u)]
      },2,1)
    }
  }
  for(const s of sides)headlights(m,skin,s,centre(.902),rear)
  // Only one wiper. The blade lies almost horizontally just above the sill.
  const p=skin(.047),arm=skin(.061)
  m.rod(trim,graphite,skin(.001)(-.836,sill-.124),arm(-.836,sill-.124),.025,10)
  m.tube(trim,0x191c1e,[arm(-.836,sill-.124),arm(-.741,sill-.077),arm(-.449,sill+.093),arm(-.295,sill+.143)],.011,6)
  m.tube(rubber,0x121619,[p(-.638,sill+.139),p(-.289,sill+.151),p(.029,sill+.154)],.012,6)
  if(m.detailed){
    m.tube(trim,graphite,[arm(-.576,sill+.143),arm(-.29,sill+.16),arm(-.036,sill+.159)],.006)
    m.rod(chrome,0x767974,p(-.835,sill-.124),skin(.068)(-.835,sill-.124),.014,8)
  }
  // Recessed LED case behind the curved glass, above the driver's eye.
  band(trim,0x191e20,-1.302,.534,b+2.014,x=>head(x)+.03,-.024,24,2)
  const card=(rect:Rect,style:Finish,x:number,y:number,w:number,dy:number,depth:number)=>{
    const [a,z,du,dv]=rect,n=8,P=skin(depth)
    for(let i=0;i<n;i++){
      const l=x-w/2+w*i/n,r=l+w/n
      m.card(style,[a+du*i/n,z,du/n,dv],P(l,y+dy/2),P(r,y+dy/2),P(r,y-dy/2),P(l,y-dy/2))
    }
  }
  // Keep the emissive dots on the outer coating. The glass shader
  // attenuates a second layer of lit text inside the windshield.
  card(placard.service,ink,-.979,b+2.158,.435,.178,.004)
  card(placard.destination,ink,-.149,b+2.158,1.12,.216,.004)
  const number=rear?placard.tailNumber:placard.number
  // The tail region is shorter in the atlas, with proportionally smaller
  // type. Keep the stamped numerals the same physical size at both ends.
  card(number,glyph,-.898,b+.025,.416*placard.number[3]/number[3],.121,.009)
  gear(m,f)
}
