import {brakePivot,handleAngle,handleLayout,powerPivot} from './handle-layout.ts'
import {metroGrip} from './line2-controls.ts'
import {airportDesk} from './airport-desk.ts'
import {koreanEye} from './crew-window.ts'
import {indicatorBank,metroConsole,selectorWindows} from './metro-desk.ts'
import {metroDesk} from './metro-display.ts'
import {Vector3} from 'three'
import type { TrainSpec } from './fleet'
import {
  CoachMesh, alloy, board, chrome, control, desk, flatAt, light, monitor, rail, rubber, sideAt, sides, topAt,
  trim, upholstery, type V, type Surface
} from './geometry'
import {placard,screen} from './printing'
import {drivingSide} from './nose'
import {cabFittings} from './fittings'
import type {CarSpace} from './shell'

const dark=0x171e24
const rubberBlack=0x191b1c
const stainless=0xc1c7c6
const panel=0x373e43
const ivory=0xd4ceb8
const bolt=0xbcbcb2

export function cabPosition(f:TrainSpec){
  if(f.code.startsWith('K'))return koreanEye(f)
  return new Vector3(-f.width*.215*drivingSide(f),f.floor+1.357,-f.length/2+1.631)
}
export function masterPosition(f:TrainSpec){
  const seoul=f.code.startsWith('K')
  const offset=f.code==='Ke'?0:!seoul||f.code==='K2'?-.022:-.019
  return new Vector3(cabPosition(f).x+offset,f.floor+(seoul?.725:.704),-f.length/2+.896)
}
// The early VVVF desk has two *rotating* arms, a separate direction selector
// and a dark spherical brake knob. See 전기동차 일반 교재 pp. 7–8.
// https://cfile207.uf.daum.net/attach/251DB24B5211C344205BE0#page=7
export function rotaryPosition(f:TrainSpec,brake:boolean){
  const p=brake?brakePivot:powerPivot
  return new Vector3(cabPosition(f).x+p.x,f.floor+p.height,-f.length/2+p.z)
}

export function rotaryHandle(m:CoachMesh,brake:boolean){
  if(brake){
    m.rod(rail,stainless,[0,-.012,0],[0,.009,0],.037,24,.033)
    m.rod(chrome,bolt,[0,.009,0],[0,.016,0],.022,18,.018)
    m.rod(rail,0xc7c9c5,[.026,0,0],[.144,.01,0],.009,14,.007)
    m.rod(trim,0x494849,[.117,.008,0],[.126,.009,0],.011,14)
    // A polished phenolic ball, with normals following the sphere even near
    // its ends. Stacked cylinders would shade the end facing the driver flat.
    m.patch(control,0x414147,(u,v)=>{
      const theta=2*Math.PI*u,phi=(v-.5)*Math.PI,r=.028*Math.cos(phi)
      return [.148+.028*Math.sin(phi),.01+r*Math.cos(theta),r*Math.sin(theta)]
    },18,12)
  }else{
    m.rod(control,ivory,[0,-.016,0],[0,.012,0],.05,24,.045)
    m.housing(control,0xcfcdbf,[.015,.012,0],[.108,.022,.034],.006,'y')
    m.rod(chrome,bolt,[.033,.01,0],[.161,.018,0],.011,16,.009)
    m.rod(rail,0xd5d8cf,[.133,.016,0],[.178,.021,.03],.01,14)
    m.rod(chrome,stainless,[.152,.021,.03],[.185,.021,.03],.014,14)
    m.rod(trim,0x343334,[.145,.021,.03],[.157,.021,.03],.017,16,.019)
    m.rod(control,0x38373a,[.154,.021,.03],[.232,.021,.03],.019,18,.017)
    m.rod(trim,0x484849,[.232,.021,.03],[.238,.021,.03],.017,18,.013)
  }
}

function twinWorktop(m:CoachMesh,x:number,b:number,z:number,korail:boolean){
  for(const brake of [false,true]){
    const pivot=brake?brakePivot:powerPivot
    const a=x+pivot.x,t=z+pivot.z,r=brake?.056:.051
    const center=(h:number):V=>[a,b+h,t]
    const u=a+(brake?.01:.032),v=z+.867
    m.housing(control,brake?0x292b30:0xd7d6cb,[u,b+.724,v],[.272,.013,.257],.011,'y')
    m.ring(rail,0x949591,topAt(b+.731),u,v,.266,.25,.01,.002)
    for(const i of sides)for(const j of sides){
      const p=u+i*.119,q=v+j*.11
      m.rod(rail,bolt,[p,b+.73,q],[p,b+.735,q],.006,8)
      m.rod(trim,dark,[p-.003,b+.735,q],[p+.003,b+.735,q],.0009,4)
    }
    m.rod(trim,dark,center(.73),center(.735),r+.018,24)
    m.rod(rail,stainless,center(.735),center(.748),r+.015,32,r+.008)
    m.rod(brake?rail:control,brake?0xaaaaa3:0xc4c1b7,center(.748),center(pivot.height-.014),r,24,r-.002)
    m.rod(trim,0x303030,center(pivot.height-.014),center(pivot.height-.009),r,24)
    // The index is fixed to the base; the arm points to the active tick.
    for(let j=0;j<=(brake?9:5);j++){
      const theta=handleAngle('twin',brake?-j:j,brake)
      const tick=(radius:number):V=>[a+Math.cos(theta)*radius,b+.732,t-Math.sin(theta)*radius]
      m.rod(control,j===9?0xb72321:brake?ivory:dark,tick(.078),tick(j===9?.104:.09),.0019,6)
      if(j===9)continue
      // Crop the N / P1–P5 / B1–B8 legends from the same vertical scale
      // used on the airport controller; the rotary desk follows an arc.
      const [u,v,w,h]=placard.notch,row=8+(brake?-j:j)
      const [px,,pz]=tick(.103)
      m.sticker(board,[u+w*.34,v+h*(5+row*36)/512,w*.64,h*32/512],
        topAt(b+.732),px,pz,.018,-.011)
    }
  }
  // A short, fixed selector mounted behind the traction arm.
  const ax=x-.257,t=z+.787
  m.rod(control,ivory,[ax,b+.731,t],[ax,b+.798,t],.033,20,.029)
  m.rod(chrome,bolt,[ax,b+.798,t],[ax,b+.816,t],.024,18)
  m.rod(trim,dark,[ax-.016,b+.817,t],[ax+.037,b+.817,t],.01,12)
  m.housing(control,0x373b41,[x-.015,b+.722,z+.865],[.24,.009,.25],.009,'y')
  m.ring(rail,0x9b9e9e,topAt(b+.727),x-.015,z+.865,.235,.245,.007,.002)
  for(let j=0;j<2;j++)for(let i=0;i<4;i++){
    const c=x-.096+i*.054,h=z+.797+j*.067
    m.rod(rail,stainless,[c,b+.726,h],[c,b+.734,h],.022,14)
    m.rod(control,[0x26906a,0x993038,0x404248,0xd2a13a][(i+j)%4],[c,b+.734,h],[c,b+.743,h],.016,14)
    m.box(board,ivory,[c,b+.729,h+.029],[.033,.002,.009])
  }
  const [u,v,w,h]=placard.register
  m.sticker(board,korail?placard.cabNumber:[u,v+h*.33,w,h*.67],topAt(b+.728),x-.015,z+.942,.158,-.042)
}

export function masterHandle(m:CoachMesh,seoul=false,lineTwo=false) {
  if(lineTwo)return metroGrip(m)
  if(seoul){
    m.rod(chrome,0x606873,[0,0,0],[0,.167,0],.012,14)
    m.rod(trim,dark,[0,.008,0],[0,.118,0],.016,14,.01)
    m.rod(control,0x34383d,[-.074,.154,0],[.072,.154,0],.026,24)
    for(const d of sides){
      m.rod(rail,0x8b8c8e,[d*.066,.154,0],[d*.071,.154,0],.027,18)
      m.rod(trim,0x222329,[d*.071,.154,0],[d*.083,.154,0],.026,18,.018)
    }
    return
  }
  m.housing(alloy,0x707474,[0,.072,0],[.052,.155,.037],.005)
  m.housing(trim,dark,[0,.098,.02],[.033,.112,.012],.003)
  m.housing(trim,0x292d30,[0,.153,0],[.076,.071,.063],.012)
  m.rod(rubber,rubberBlack,[-.113,.179,0],[.112,.179,0],.03,24)
  for(const d of sides){
    m.rod(chrome,0xb7b3a7,[.092*d,.179,0],[.101*d,.179,0],.031,12)
    m.rod(trim,0x43494d,[.11*d,.179,0],[.116*d,.179,0],.027,12)
    m.rod(trim,0x293039,[.115*d,.179,0],[.12*d,.179,0],.026,16,.021)
    for(let j=0;j<8;j++){
      const x=d*(.039+j*.006)
      m.rod(rubber,0x242629,[x,.179,0],[x+d*.002,.179,0],.0308,16,.0308,false)
    }
    m.rod(chrome,0x909493,[d*.022,.146,.029],[d*.022,.146,.034],.0043,7)
  }
  m.housing(control,0x62676b,[0,.205,.001],[.139,.014,.025],.006,'y')
  m.housing(rail,0x9a9b97,[0,.208,.001],[.125,.012,.017],.004,'y')
}
/** Slanted monitor bezel, raised screw heads and hardware buttons. */
function instrument(m:CoachMesh,center:number,floor:number,front:number,label:string,silver=false,compact=false){
  // The narrower KORAIL units sit above the controller grip. Scale the entire
  // mounting plane (including the key strip), leaving the glass aspect intact.
  const scale=compact?.79:1
  const face=(dx:number,dy:number,d=0):V=>[center+scale*dx,floor+.908+(compact?.023:0)+scale*dy,
    front+.615-.402*scale*dy+d]
  const layer=(d:number):Surface=>(x,y)=>face(x,y,d)
  m.round(desk,0x121718,layer(.008),0,0,.496,.346,.009)
  m.ring(trim,0x5d6060,layer(.009),0,0,.49,.34,.012,.008,layer(.016))
  m.ring(control,silver?0xbac1c4:0x202225,layer(.016),0,0,.475,.325,.008,.022,layer(.023))
  m.ring(trim,0x131718,layer(.023),0,0,.431,.281,.004,.008,layer(.018))
  m.card(monitor,screen[label],face(-.208,.133,.018),face(.208,.133,.018),face(.208,-.133,.018),face(-.208,-.133,.018))
  for(const d of sides)for(const v of sides){
    m.rod(rubber,0x0e1113,face(d*.226,v*.148,.021),face(d*.226,v*.148,.024),.0062,10)
    m.rod(alloy,bolt,face(d*.226,v*.148,.023),face(d*.226,v*.148,.025),.0046,8)
    m.rod(rubber,dark,face(d*.226-.0022,v*.148,.025),face(d*.226+.0022,v*.148,.025),.00084,4)
  }
  for(let i=0;i<8;i++){
    const x=-.15+i*.041
    m.housing(control,i===2?0xca9b54:0x6d7376,face(x,-.153,.025),[.029*scale,.012*scale,.008],.002,'z',2)
  }
}
// Three pressure faces and a digital repeater share the narrow instrument
// wing. Older cabs place that wing on the right, opposite the radio panel.
function pressureWing(m:CoachMesh,x:number,b:number,z:number,width:number,side:number){
  const skew=side*.48,tilt=.27
  const face=(d:number):Surface=>(u,v)=>[x+u,b+.921+v,z+.655+skew*u+Math.abs(skew)*width/2-tilt*v+d]
  const frame=([u,v]:number[])=>face(0)(u*(width/2-.004),v*.15)
  const rim=[[-1,1],[1,1],[1,-1],[-1,-1]].map(frame)
  m.loft(desk,0x393b43,rim,rim.map(([a,y]):V=>[a,y,z+.47]),true)
  m.round(control,0x383b42,face(0),0,0,width,.3,.012)
  m.ring(rail,0x979a99,face(.003),0,0,width-.011,.288,.009,.003)
  m.rod(control,0x45474b,rim[0],rim[1],.01,12)
  for(const d of sides)for(const v of sides){
    const u=d*(width/2-.019)
    m.rod(rail,bolt,face(.003)(u,v*.132),face(.007)(u,v*.132),.004,8)
  }
  // Orthogonal unit vectors on the angled plate keep the dials circular.
  const dx=1/Math.hypot(1,skew),dy=1/Math.hypot(1,tilt*dx)
  const lean=skew*tilt*dx*dx*dy
  for(let i=0;i<3;i++){
    const u=(i-1)*width*.305
    const size=width*.26
    const dial=(d:number):Surface=>(a,h)=>face(d)(u+dx*a+lean*h,.038+dy*h)
    m.round(trim,dark,dial(.003),0,0,size+.018,size+.018,(size+.018)/2)
    m.sticker(monitor,screen['dial'+i],dial(.012),0,0,size,size)
    m.ring(rail,stainless,dial(.013),0,0,size+.009,size+.009,(size+.009)/2,.006,dial(.017))
  }
  m.round(rubber,0x101317,face(.006),0,-.082,.146,.065,.006)
  m.ring(rail,0x888988,face(.008),0,-.082,.143,.063,.005,.003)
  m.sticker(monitor,screen.speedReadout,face(.012),0,-.082,.121,.047)
  // Follow the swept lower edge down to the desk instead of a rectangular
  // pedestal protruding over the outer bank of switches.
  const lip=[rim[3],rim[2]]
  m.loft(desk,0x343740,lip,lip.map(([a,,t]):V=>[a,b+.712,t+.006]))
  m.housing(desk,0x343740,[x,b+.652,z+.597],[width,.235,.268],.014)
}

function korailControls(m:CoachMesh,x:number,b:number,z:number,modern:boolean){
  const bank=x+(modern?.453:-.453)
  const plate=(d:number):Surface=>(u,v)=>[bank+u,b+.924+v,z+.616-.402*v+d]
  m.round(control,0x33363a,plate(.003),0,0,.255,.299,.006)
  m.ring(rail,0xb8b6ae,plate(.005),0,0,.248,.296,.008,.003)
  for(const i of sides)for(const j of sides)
    m.rod(rail,bolt,plate(.004)(i*.112,j*.136),plate(.009)(i*.112,j*.136),.004,8)
  indicatorBank(m,plate,true)
  selectorWindows(m,plate)
  instrument(m,x+(modern?-.291:-.108),b,z,'speed',false,true)
  instrument(m,x+(modern?.111:.321),b,z,'consist',modern,true)
  pressureWing(m,x+(modern?-.805:.89),b,z,modern?.39:.494,modern?-1:1)
  // A removable switch strip beside the speed display.
  if(modern){
    const stack=(d:number):Surface=>(u,v)=>[x-.551+u,b+.924+v,z+.617-.402*v+d]
    m.round(control,0x282c30,stack(.003),0,0,.11,.3,.007)
    m.ring(rail,0xa3a8a8,stack(.006),0,0,.105,.292,.006,.003)
    for(let i=0;i<3;i++){
      const v=.088-i*.088
      m.rod(rail,stainless,stack(.005)(0,v),stack(.023)(0,v),.028,18)
      m.rod(control,[0x379774,0xbe3029,0xe9b636][i],stack(.022)(0,v),stack(.034)(0,v),.021,18,.018)
    }
  }
}

function korailWorktop(m:CoachMesh,x:number,b:number,z:number,twin:boolean){
  const plate=(u:number,v:number,w:number,h:number)=>{
    m.housing(desk,0x404247,[x+u,b+.719,z+v],[w,.006,h],.007,'y')
    m.ring(rail,0x909393,topAt(b+.7225),x+u,z+v,w-.008,h-.008,.008,.002)
    for(const i of sides)for(const j of sides){
      const a=x+u+i*(w/2-.012),t=z+v+j*(h/2-.012)
      m.rod(rail,bolt,[a,b+.722,t],[a,b+.725,t],.004,8)
      m.rod(trim,dark,[a-.002,b+.725,t],[a+.002,b+.725,t],.0008,4)
    }
  }
  m.housing(desk,0x373a40,[x-.809,b+.659,z+.835],[.404,.119,.393],.021)
  plate(-.794,.957,.302,.13)
  // Fan and saloon switch legends face the driver on the left return.
  m.sticker(board,placard.cabStrip,topAt(b+.724),x-.794,z+.956,.272,-.102)
  for(let i=0;i<8;i++){
    const a=x-.913+i*.034
    m.rod(rail,stainless,[a,b+.724,z+.968],[a,b+.734,z+.968],.012,10)
    m.rod(control,i===5?0xa6302a:0x363a40,[a,b+.733,z+.968],[a,b+.764,z+.977],.007,10)
  }
  if(twin)return
  plate(-.313,.87,.329,.248)
  plate(.112,.87,.111,.245)
  plate(.293,.87,.204,.226)
  plate(.508,.872,.169,.232)
  for(const u of [-.365,-.197])for(const d of sides)
    m.box(rail,0xbebcba,[x+u+d*.025,b+.744,z+.805],[.005,.047,.048])
  for(const a of [-.064,.026])for(let i=0;i<13;i++)
    m.box(rail,0xd4cfbf,[x+a,b+.726,z+.774+i*.017],[i===6?.014:.008,.002,.002])
  for(const a of [.109,.505]){
    m.rod(rail,stainless,[x+a,b+.722,z+.885],[x+a,b+.731,z+.885],.036,16)
    m.rod(rubber,dark,[x+a,b+.731,z+.885],[x+a,b+.737,z+.885],.029,16)
  }
  m.box(control,0x464749,[x+.505,b+.746,z+.885],[.014,.024,.047])
}

// Auxiliary air gauges, switch bank and radio keypad on the extended desk.
function seoulPanel(m:CoachMesh,x:number,y:number,z:number,color:number,cctv:boolean,legacy:boolean){
  if(cctv){
    // The outboard fascia turns towards the driver and leans back.
    const face=(depth:number):Surface=>(u,v)=>[x-.046+.886*u+.09*v,y+.932+.981*v,z+.797+.464*u-.173*v+depth]
    m.housing(desk,color,[x,y+.856,z+.535],[.539,.439,.315],.026)
    m.round(control,0x26292f,face(-.012),0,0,.494,.335,.019)
    m.ring(rail,0x868888,face(-.009),0,0,.472,.308,.009,.003)
    m.ring(trim,0x101218,face(-.009),0,0,.418,.268,.012,.009,face(-.002))
    for(const a of sides)for(const b of sides)
      m.rod(chrome,bolt,face(-.012)(a*.223,b*.142),face(-.006)(a*.223,b*.142),.006,8)
    const corners=[[-.246,.159],[.246,.159],[.246,-.159],[-.246,-.159]]
    const rim=corners.map(([u,v])=>face(-.012)(u,v))
    m.loft(desk,color,rim,rim.map(([a,h]):V=>[a,h,z+.491]),true)
    m.rod(control,0x48494a,rim[0],rim[1],.009,12)
  }else if(!legacy){
    m.housing(desk,color,[x,y+.864,z+.593],[.536,.464,.358],.027)
    m.housing(control,0x1b242a,[x,y+.941,z+.779],[.504,.266,.048],.014)
    for(const side of sides){
      const cx=x+side*.119,cy=y+.944
      const face=(angle:number,r:number,depth:number):V=>[cx+Math.cos(angle)*r,cy+Math.sin(angle)*r,z+depth]
      m.rod(trim,0x090d10,face(0,0,.798),face(0,0,.823),.106,32)
      m.rod(chrome,stainless,face(0,0,.822),face(0,0,.83),.096,32)
      m.sticker(monitor,screen[side<0?'dial0':'dial1'],flatAt(z+.832),cx,cy,.18,.18)
      m.ring(chrome,stainless,flatAt(z+.833),cx,cy,.188,.188,.094,.006)
    }
  }
  m.housing(desk,color,[x,y+.65,z+.907],[.546,.13,.38],.014)
  for(let i=0;i<5;i++)for(let j=0;j<3;j++){
    const t=legacy||cctv?z+.916+.053*j:z+.819+.071*j
    m.box(control,0x1b2428,[x-.172+i*.057,y+.719,t],[.052,.016,.05])
    m.box(i===j?light:control,i===j?0x85c8ad:0x919b96,[x-.172+i*.057,y+.734,t],[.037,.015,.034])
  }
  const t=legacy||cctv?z+1.006:z+.933
  m.rod(rubber,dark,[x+.163,y+.715,t],[x+.163,y+.76,t],.062,18)
  m.rod(control,0xbd2e22,[x+.163,y+.758,t],[x+.163,y+.808,t],.046,18)
}

export function driverCab(m:CoachMesh,f:TrainSpec,g:CarSpace,unoccupied=false){
  const b=f.floor,z=-f.length/2,d=drivingSide(f),x=cabPosition(f).x
  if(f.code==='Ke'&&!unoccupied)return airportDesk(m,x,b,z)
  const body=f.code.startsWith('K')?0x33353d:f.code==='G'?0x676959:f.code==='N'?0x978c7c:0x5b6265
  const L=x-.614,R=x+.614
  // An equipment pedestal under the console, then a single radiused main fascia.
  m.box(desk,0x343934,[x,b+.376,z+.563],[1.19,.741,.224])
  const crossSection:[number,number][]=[
    [.425,.527],[.975,.527],[1.003,.536],[1.017,.551],[1.021,.664],[1.011,.689],[.993,.705],
    [.737,.707],[.701,.717],[.696,.729],[.537,1.093],[.501,1.11],[.452,1.101],[.437,1.029],[.423,.769]
  ]
  const sidePanel=(a:number)=>crossSection.map(([u,v]):V=>[a,b+v,z+u])
  m.loft(desk,body,sidePanel(L),sidePanel(R),true)
  for(const a of [L,R])m.fill(desk,body,(u,v)=>[a,b+v,z+u],crossSection)
  m.quad(desk,panel,[L+.022,b+.728,z+.692],[R-.022,b+.728,z+.692],[R-.022,b+1.086,z+.545],[L+.022,b+1.086,z+.545])
  m.box(rubber,0x202527,[x,b+1.102,z+.512],[1.244,.029,.071])
  m.box(control,0x333839,[x,b+.665,z+1.021],[1.207,.013,.011])
  if(unoccupied){
    m.box(rubber,0x242a31,[x,b+.819,z+1.594],[.46,.77,.083])
    m.box(desk,0x4b4d4f,[d*(g.half-.298),b+.619,z+.69],[.299,1.19,.481])
    return
  }
  if(metroDesk(f.code))return metroConsole(m,x,b,z,f.code)
  if(f.code.startsWith('K')){
    const korail=f.code==='K1',modern=f.number.startsWith('312')||!korail
    const gauge=x-.446
    if(korail)korailControls(m,x,b,z,modern)
    else{
      instrument(m,x+.005,b,z,'consist',true)
      instrument(m,x-.449,b,z,'speed')
      const bank=x+.398
      m.housing(control,0x191922,[bank,b+.917,z+.642],[.248,.324,.086],.015)
      for(let row=0;row<3;row++)for(let col=0;col<3;col++){
        const xx=bank+(col-1)*.07,y=b+1.015-row*.093
        m.rod(chrome,stainless,[xx,y,z+.68],[xx,y,z+.696],col?.018:.03,16)
        m.rod(col===0||row===2?light:control,[0x26b186,0xc92325,0xf0c22d][row],[xx,y,z+.695],[xx,y,z+.702],col?.013:.023,16)
        m.box(board,0xdeded7,[xx,y-.037,z+.686],[.032,.009,.002])
      }
    }
    if(!modern){
      m.box(desk,body,[x-.719,b+.839,z+.621],[.294,.45,.305])
      m.housing(control,0x12171f,[x-.699,b+.918,z+.781],[.335,.249,.036],.013)
      m.housing(trim,0x233944,[x-.699,b+.93,z+.802],[.305,.186,.01],.009)
      m.ring(rail,0x717477,flatAt(z+.808),x-.699,b+.93,.304,.187,.009,.003)
      for(let j=0;j<6;j++)
        m.housing(control,0x56575c,[x-.797+j*.039,b+.813,z+.807],[.025,.012,.008],.003)
      m.rod(light,0xec991b,[x-.57,b+.812,z+.803],[x-.57,b+.812,z+.811],.004,8)
    }
    // On Line 9 the gauges stand on the left, clear of the signalling display.
    seoulPanel(m,x+(d<0?-.98:.89),b,z,body,korail&&modern,!modern)
    m.housing(control,0x131920,[x,b+.71,z+.867],[1.16,.014,.284],.009,'y')
    const twin=handleLayout(f.code,f.number)==='twin'
    if(korail)korailWorktop(m,x,b,z,twin)
    if(!korail||!modern)for(let j=0;j<14;j++){
      const cx=x-.319+j*.045
      m.box(rail,stainless,[cx,b+.76,z+.717],[.041,.046,.012])
      m.box(j%3?control:light,[0xc08d19,0xdb3533,0x25864c,0xebb327][j%4],[cx,b+.764,z+.728],[.033,.031,.012])
    }
    if(twin)twinWorktop(m,x,b,z,korail)
    else{
      for(let j=0;j<5;j++)for(let k=0;k<2;k++){
        const cx=gauge+.025+j*.056,zz=z+.805+k*.085
        m.rod(chrome,bolt,[cx,b+.718,zz],[cx,b+.749,zz],.022,16)
        m.rod(control,[0x939397,0xdd2929,0x29965e,0xd2ac30,0x34926b][j],[cx,b+.748,zz],[cx,b+.757,zz],.018,16)
        m.box(board,ivory,[cx,b+(korail?.724:.72),zz+.028],[.028,.002,.009])
      }
      m.sticker(board,korail?placard.cabNumber:placard.ad3,topAt(b+.724),x-.304,z+.965,.148,-.04)
      m.box(chrome,bolt,[x-.019,b+.721,z+.873],[.085,.007,.24])
      m.box(rubber,dark,[x-.019,b+.727,z+.873],[.066,.006,.23])
      m.sticker(board,placard.notch,topAt(b+.731),x+.028,z+.874,.03,-.214)
      m.rod(chrome,bolt,[x+.109,b+.717,z+.886],[x+.109,b+.795,z+.877],.007,8)
      m.rod(rubber,dark,[x+.109,b+.792,z+.877],[x+.109,b+.816,z+.875],.021,12)
      for(let i=0;i<4;i++)for(let j=0;j<3;j++){
        m.box(control,0x353537,[x+.231+i*.041,b+.725,z+.805+j*.064],[.039,.01,.052])
        m.box(light,i===3&&j===2?0xcc2a2d:0x47b57b,[x+.231+i*.041,b+.737,z+.805+j*.064],[.026,.01,.026])
      }
    }
    const a=x+(korail?modern?.551:-.553:.438)
    const mic=(t:number):V=>[a+(korail?(modern?-.051:.051):-.117)*t*t,b+.749+t*.425,z+.922-.07*t]
    m.housing(trim,dark,mic(0),[.065,.057,.063],.008)
    for(let i=0;i<36;i++)m.rod(rubber,i%2?0x35383d:0x232528,mic(i/36),mic((i+1)/36),.008,8)
    m.rod(chrome,bolt,mic(1),mic(1.04),.019,12)
    m.rod(rubber,dark,mic(1.02),mic(1.135),.021,14)
    m.rod(chrome,bolt,mic(1.13),mic(1.14),.021,14)
    m.box(desk,body,[x,b+.235,z+1.55],[.332,.445,.359])
    m.housing(upholstery,0x326dac,[x,b+.478,z+1.536],[.503,.091,.47],.041)
    m.housing(upholstery,0x326dac,[x,b+.824,z+1.876],[.51,.694,.098],.045)
    return
  }
  instrument(m,x-.298,b,z,'speed')
  instrument(m,x+.269,b,z,'consist')
  m.box(desk,0x191f22,[x-.013,b+.864,z+.658],[.053,.182,.039])
  for(let j=0;j<6;j++){
    const y=b+.927-j*.024
    m.box(j===0||j===4?light:control,[0x72e8a3,0x382e21,0x544f3b,0x3c2826,0xe3a94c,0x131e27][j],[x-.013,y,z+.68],[.032,.011,.007])
  }
  // Throttle scale and instrument legends occupy the shallow horizontal shelf.
  const base=b+.711
  cabFittings(m,x,z,b,d)
  m.sticker(board,placard.cabStrip,topAt(base+.003),x+.315,z+.846,.411,-.126)
  for(let j=0;j<8;j++){
    const v=x+.138+j*.051,zz=z+.879
    m.box(rubber,0x262b2c,[v,base+.006,zz],[.035,.009,.031])
    const color=j===2?0xab2c1e:j===4?0x2c9945:0xe4e3d2
    m.rod(control,color,[v,base+.013,zz],[v,base+.039,zz+(j%3===0?.009:-.008)],.009,7)
  }
  for(const a of [L+.038,R-.038]){
    for(const zz of [z+.763,z+.976])m.rod(chrome,bolt,[a,base-.004,zz],[a,base+.002,zz],.007,6)
    m.rod(trim,bolt,[a,b+.605,z+1.01],[a,b+.605,z+1.02],.009,7)
  }
  for(let j=0;j<3;j++){
    const p=x-.197-j*.061
    m.rod(trim,0x202323,[p,base,z+.821],[p,base+.014,z+.821],.024,10)
    m.rod(control,[0x379764,0x454947,0xaf3528][j],[p,base+.012,z+.821],[p,base+.025,z+.821],.017,10)
  }
  m.box(rubber,dark,[x-.397,base+.023,z+.875],[.037,.054,.106])
  m.rod(trim,0x383939,[x-.396,base+.015,z+.844],[x-.396,base+.091,z+.866],.011,8)
  m.rod(rubber,0x21292c,[x-.429,base+.091,z+.866],[x-.358,base+.091,z+.866],.014,9)
  m.rod(control,0xe8dcc4,[x+.321,b+.613,z+1.015],[x+.321,b+.613,z+1.032],.021,10)
  m.rod(control,0xe8dcc4,[x+.391,b+.613,z+1.015],[x+.391,b+.613,z+1.032],.021,10)
  // Driver's seat, under-console pedals and a gooseneck public-address microphone.
  m.box(desk,0x525a5b,[x,b+.219,z+1.47],[.314,.444,.318])
  m.box(upholstery,0x263b50,[x,b+.468,z+1.466],[.472,.101,.429])
  m.box(upholstery,0x253749,[x,b+.755,z+1.713],[.473,.574,.082])
  m.box(upholstery,0x283e51,[x,b+1.062,z+1.711],[.392,.115,.08])
  m.box(rubber,0x172124,[x,b+.069,z+.871],[.673,.074,.291])
  for(const a of sides)m.box(desk,0x5f6361,[x+a*.103,b+.124,z+.897],[.127,.037,.142])
  const mic=x+.551*d
  m.housing(rubber,0x202526,[mic,b+.742,z+.966],[.077,.043,.068],.009,'y')
  m.tube(rail,stainless,[[mic,b+.754,z+.966],[mic,b+.86,z+.953],[mic-d*.019,b+.933,z+.895],[mic-d*.047,b+.953,z+.823]],.0075,8)
  m.rod(trim,0x25272a,[mic-d*.047,b+.953,z+.823],[mic-d*.065,b+.961,z+.793],.014,9)
  for(let i=0;i<5;i++)m.rod(trim,0x656668,[mic-d*(.046+i*.003),b+.953+i*.001,z+.823-i*.005],[mic-d*(.047+i*.003),b+.954+i*.001,z+.822-i*.005],.0146,9)
  // Auxiliary cabinet, grab rails and folded evacuation ladder alongside the desk.
  const a=d*(g.half-.284)
  m.box(desk,0x8b8678,[a,b+.657,z+.628],[.309,1.288,.511])
  m.box(control,0x333a40,[a,b+1.015,z+.898],[.284,.39,.032])
  m.sticker(board,placard.status,flatAt(z+.918),a,b+1.077,.26,.132)
  for(let i=0;i<4;i++)m.rod(control,i===2?0x9a1a14:0x9c9c97,[a+(i-1.5)*.057,b+.95,z+.917],[a+(i-1.5)*.057,b+.95,z+.947],.013,7)
  for(const q of [.212,.735])m.rod(rail,stainless,[d*q,b+.049,z+.397],[d*q,b+.846,z+.397],.023,8)
  for(let i=0;i<5;i++)m.box(alloy,0xa6abb0,[d*.474,b+.115+i*.148,z+.416],[.52,.042,.052])
  for(const q of [.321,.618])m.box(control,0xcfab29,[d*q,b+.396,z+.465],[.032,.674,.024])
  const left=-d*(g.half-.138)
  const intercomZ=z+1.013
  m.housing(desk,0xa4a190,[left,b+1.071,intercomZ],[.052,.807,.371],.021,'x')
  m.housing(trim,0x383d3d,[left+d*.039,b+1.019,intercomZ],[.036,.381,.206],.016,'x')
  m.housing(desk,0xabae9e,[left+d*.058,b+1.019,intercomZ],[.011,.349,.189],.009,'x')
  m.housing(rubber,0x21262a,[left+d*.067,b+1.022,intercomZ+.042],[.016,.299,.091],.012,'x')
  const handset=(p:number,q:number):V=>[left+d*p,b+1.023+q,intercomZ+.044]
  m.tube(rubber,0x161d20,[handset(.077,-.116),handset(.096,-.102),handset(.105,-.08),handset(.108,-.048),
    handset(.108,.064),handset(.105,.089),handset(.093,.109),handset(.077,.12)],.018,10)
  for(const k of sides) {
    m.housing(trim,0x34393a,handset(.079,k*.126),[.049,.064,.068],.012,'x')
    for(let j=0;j<4;j++){
      const p=handset(.105,k*.126+(j-1.5)*.008)
      m.box(rubber,0x14191b,p,[.002,.003,.043])
    }
    for(const j of sides)m.rod(alloy,0x959a94,[left+d*.061,b+1.02+k*.151,intercomZ+j*.081],[left+d*.068,b+1.02+k*.151,intercomZ+j*.081],.005,6)
  }
  m.housing(trim,0x17232a,[left+d*.069,b+1.12,intercomZ-.047],[.014,.058,.071],.003,'x')
  m.box(light,0x62a991,[left+d*.077,b+1.125,intercomZ-.047],[.003,.017,.048])
  for(let j=0;j<4;j++)for(const k of sides)m.housing(control,j===3&&k===1?0xa44231:0x45494c,
    [left+d*.069,b+1.054-j*.037,intercomZ-.047+k*.018],[.012,.023,.026],.003,'x',2)
  for(let j=0;j<6;j++)m.box(rubber,0x232721,[left+d*.067,b+.884+j*.006,intercomZ-.045],[.006,.003,.063])
  m.sticker(board,placard.driver,sideAt(left+d*.029),intercomZ-.009,b+1.329,-d*.211,.086)
  m.ring(trim,0x5d5f5c,sideAt(left+d*.029),intercomZ-.009,b+1.329,.218,.092,.002,.002)
  // Breaker panel mounted above the handset. Each legend belongs to the
  // physical toggle directly above it, with the bank mirrored in the Oedo cab.
  m.housing(desk,0xb3af9c,[left,b+1.596,intercomZ],[.051,.257,.37],.014,'x')
  m.housing(trim,0x757671,[left+d*.025,b+1.596,intercomZ],[.012,.216,.309],.009,'x')
  m.sticker(board,placard.breakers,sideAt(left+d*.032),intercomZ,b+1.596,-d*.286,.194)
  for(let j=0;j<6;j++){
    const u=intercomZ+d*(2.5-j)*.0445,v=b+1.651
    m.housing(rubber,0x15181a,[left+d*.035,v,u],[.013,.042,.035],.003,'x',2)
    m.rod(trim,0x80827e,[left+d*.041,v,u],[left+d*.048,v,u],.0103,7)
    m.rod(control,j===1||j===4?0xa02c25:0x303732,
      [left+d*.046,v,u],[left+d*.068,v+(j===4?-.016:.016),u],.007,8,.009)
  }
  m.box(desk,0x8b8a7b,[left,b+1.794,intercomZ],[.041,.153,.121])
  for(const k of sides)m.rod(chrome,0x888880,[left+d*.02,b+1.694,intercomZ+k*.166],
    [left+d*.03,b+1.694,intercomZ+k*.166],.006,7)
  for(const k of sides)for(const h of [.707,1.431])m.rod(alloy,0x92958f,[left+d*.026,b+h,intercomZ+k*.15],[left+d*.031,b+h,intercomZ+k*.15],.007,8)
  const cable:V[]=[]
  for(let i=0;i<54;i++){
    const t=i/53
    cable.push([left+d*(.076+.007*Math.cos(t*98)),b+.904-.19*Math.sin(Math.PI*t)+.007*Math.sin(t*98),intercomZ+.044-t*.091])
  }
  m.tube(rubber,0x111819,cable,.005,4)
  // Ceiling header and a sliding sun-screen cassette above the windscreen.
  const y=g.ceiling-.125
  m.box(desk,ivory,[0,y,z+.622],[g.half*1.691,.228,.194])
  m.rod(trim,0x393f40,[x-.529,y-.14,z+.684],[x+.529,y-.14,z+.684],.026,9)
  m.box(desk,0x393e3f,[x,y-.164,z+.647],[1.047,.057,.027])
  for(const k of sides){
    const u=x+k*.418
    m.housing(trim,0x5c5e59,[u,y-.151,z+.673],[.041,.089,.027],.006)
    m.rod(chrome,0xb2b29b,[u,y-.163,z+.686],[u,y-.163,z+.694],.0065,8)
    m.rod(trim,0x51555a,[u,y-.187,z+.669],[u,y-.218,z+.668],.006,7)
  }
  m.rod(rubber,0x2c3336,[x-.452,y-.218,z+.669],[x+.452,y-.218,z+.669],.009,9)
}
