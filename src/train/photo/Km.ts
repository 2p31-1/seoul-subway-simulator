import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {clamp,chrome,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V} from '../geometry.ts'
import {placard} from '../printing.ts'

// Gimpo Goldline 1119, the recessed six-sided light housings on 1228,
// and the continuous brown sweep around the glazed side of the two cars.
// https://cdn.redaily.co.kr/news/photo/202504/11840_22962_3635.jpg
// https://cdn.redaily.co.kr/news/photo/202407/8393_13596_271.jpg
// https://img.seoul.co.kr/img/upload/2019/08/09/SSI_20190809135421.jpg
const gold=0xbb925d,bronze=0x362827,black=0x11151b

// Surface coordinates are metres above the floor and observer's right.
// Each section gives the outer mask and the clear aperture in half-widths.
// The outlines are estimated from photographs for this game's bodyshell.
type Row=[y:number,mask:number,glass:number]
export type Skin=(depth?:number)=>Surface
export function moulding(m:CoachMesh,f:TrainSpec,g:CarSpace,rows:Row[],body:number,mask:number,
  bow:number,rake:(y:number)=>number){
  const h=g.half,b=f.floor,z=-f.length/2,eave=g.eave-b
  const S:Skin=(depth=0)=>(x,y)=>{
    const t=Math.abs(x)/h,k=clamp((t-.72)/.28)
    const setback=bow*(.39*t*t+.61*(1-Math.sqrt(1-k*k)))
    return [-x,b+y,z+.075+setback+rake(y)*(1-.79*t**4)-depth]
  }
  const front=S(),n=m.distant?5:10
  for(let i=1;i<rows.length;i++){
    const a=rows[i-1],q=rows[i]
    const nv=m.distant?1:Math.max(1,Math.ceil((q[0]-a[0])/.3))
    const band=(mat:Finish,color:number,u0:number,u1:number,v0:number,v1:number,count:number)=>{
      if(u0===u1&&v0===v1)return
      m.patch(mat,color,(u,v)=>front(h*mix(mix(u0,u1,u),mix(v0,v1,u),v),mix(a[0],q[0],v)),count,nv)
    }
    for(const d of sides){
      band(paint,body,d*a[1],d,d*q[1],d,n)
      band(paint,mask,d*a[2],d*a[1],d*q[2],d*q[1],n)
    }
    band(pane,0x182a35,-a[2],a[2],-q[2],q[2],n*2)
  }
  const cap=(x:number)=>eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  for(const d of sides){
    m.patch(paint,body,(u,v)=>{
      const y=mix(-.225,eave,v)
      return [-d*h,b+y,mix(front(d*h,y)[2],g.front,u)]
    },1,9)
  }
  const last=rows.at(-1)![0]
  m.patch(paint,body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI)
    return front(x,mix(last,cap(x),v))
  },4*n,3)
  for(const top of [true,false]){
    m.patch(top?paint:trim,top?body:0x34363a,(u,v)=>{
      const x=h*Math.sin((u-.5)*Math.PI),y=top?cap(x):-.225
      return [-x,b+y,mix(front(x,y)[2],g.front,v)]
    },4*n,1)
  }
  return S
}

// Follow the bowed mask, including at the corners of the LED glazing.
export function legend(m:CoachMesh,S:Skin,key:Rect,x:number,y:number,w:number,h:number,isNumber=false){
  const [u,v,du,dv]=key,P=S(.026),n=m.distant?4:10
  for(let i=0;i<n;i++){
    const a=x+w*(i/n-.5),b=a+w/n
    m.card(isNumber?glyph:ink,[u+du*i/n,v,du/n,dv],P(a,y+h/2),P(b,y+h/2),P(b,y-h/2),P(a,y-h/2))
  }
}

export function wiper(m:CoachMesh,S:Skin,pivot:[number,number],joint:[number,number],tip:[number,number]){
  if(m.distant)return
  m.rod(trim,0x353a3d,S()(...pivot),S(.055)(...pivot),.039,10,.027)
  m.rod(rubber,0x15181a,S(.048)(...pivot),S(.071)(...joint),.011,6)
  m.rod(trim,0x41464a,S(.072)(...joint),S(.052)(...tip),.009,6)
  const points:V[]=[]
  for(let i=0;i<=7;i++){
    const t=mix(-.86,1,i/7)
    points.push(S(.034)(mix(joint[0],tip[0],t),mix(joint[1],tip[1],t)))
  }
  m.tube(rubber,0x15171b,points,.012,5)
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const S=moulding(m,f,g,[
    [-.225,0,0],[.058,0,0],[.074,.316,0],[.116,.424,0],[.19,.496,0],[.31,.55,0],
    [.49,.584,0],[.85,.614,0],[.86,.615,.504],[.9,.617,.532],
    [1.68,.663,.603],[1.74,.666,.591],[1.76,.667,0],[2.22,.742,0],
    [2.275,.752,0]
  ],gold,0x24222a,.298,y=>.184*(y-.12)**2/3.4)
  const h=g.half
  // The dark crown folds over the roof, unlike the bronze side cheeks.
  m.patch(paint,0x24222a,(u,v)=>{
    const x=(2*u-1)*h*.752
    return S(.009)(x,mix(2.272,g.eave-f.floor+(f.height-g.eave)*(1-(x/h)**2)**.29,v))
  },26,3)
  m.patch(paint,black,(u,v)=>S(.011)((2*u-1)*h*.343,-.219+.123*v),12,1)
  // The moulding is proud of the inset dark mask. A brushed metal reveal
  // surrounds the lower U; the wider chocolate ribbon wraps onto the flanks.
  for(const d of sides){
    const curve:V[]=[]
    for(const [x,y] of [[0,.061],[.318,.061],[.426,.11],[.498,.184],[.556,.31],[.59,.492],[.628,.94],[.681,1.78],[.753,2.23]]){
      curve.push(S(.012)(d*h*x,y))
    }
    m.tube(trim,0xbda688,curve,.014,6)
    const sweep=(x:number)=>-.219+.565*clamp((x-.343)/.657)**2.48
    m.patch(paint,bronze,(u,v)=>{
      const x=.343+.657*u
      return S(.011)(d*x*h,mix(sweep(x),sweep(x)+.123+.464*u**3,v))
    },20,2)
    m.patch(paint,bronze,(u,v)=>{
      const y=mix(.346,.933,v),z=S()(h,y)[2]
      return [d*(h+.002),f.floor+y,mix(z-.011,g.front+.001,u)]
    },1,3)
    // Small upper eyebrow and dark sill return of the windshield.
    const edge=S(.012)
    m.tube(rubber,0x0d1116,[edge(0,.86),edge(.5*d*h,.86),edge(.534*d*h,.9),
      edge(.604*d*h,1.68),edge(.59*d*h,1.742),edge(0,1.757)],.017,6)
    for(const tail of [false,true]){
      const x=d*(tail?.382:.594),y=tail?.443:.569
      const center=S(.023)(x,y),outer=S(.057)(x,y)
      m.rod(rubber,0x0b0c0f,S(-.018)(x,y),outer,.14,6,.128)
      m.rod(trim,0x545258,outer,S(.063)(x,y),.109,6,.1)
      m.rod(tail===rear?led:paint,tail?rear?0xff2720:0x80282c:rear?0x828281:0xfff5d7,
        S(.063)(x,y),S(.068)(x,y),.084,6)
      if(!m.distant)for(let j=0;j<6;j++){
        const t=Math.PI*j/3,dx=.053*Math.cos(t),dy=.053*Math.sin(t)
        const P=(depth:number):V=>[center[0]+dx,center[1]+dy,center[2]-depth]
        m.rod(tail===rear?led:trim,tail?0xf8584d:0xfffbed,P(.045),P(.049),.013,6)
      }
    }
  }
  m.rod(trim,0x343336,S()(0,.431),S(.069)(0,.431),.127,18,.099)
  m.rod(rubber,0x090d11,S(.068)(0,.431),S(.081)(0,.431),.082,16)
  m.round(rubber,black,S(.013),0,1.968,.584,.239,.039)
  legend(m,S,placard.destination,0,1.968,.535,.184)
  legend(m,S,rear?placard.tailNumber:placard.number,0,.204,.422,.119,true)
  // Blue and gold rail symbol at the left of the indicator.
  for(const [x,color] of [[-.644,0x4268ad],[-.571,0xeff7f3],[-.498,0xf1c636]])
    m.fill(paint,color,S(.022),[[x-.031,1.89],[x+.02,2.014],[x+.135,2.014],[x+.11,1.975],[x+.054,1.975],[x+.012,1.89]])
  m.tube(paint,0x5888bc,[S(.019)(.37,1.982),S(.019)(.51,2.031),S(.019)(.654,1.963),S(.019)(.48,1.894)],.017,5)
  m.rod(chrome,0x6f6d70,S(.022)(-.085,.741),S(.022)(.227,.741),.015,6)
  wiper(m,S,[0,.74],[-.456,1.241],[-.707,1.517])
}

// A painted window surround follows the jambs, never the moving glazing.
// Passenger doors are 29 mm behind the fixed bodyside.
export function windowBand(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,color:number,
  lower:number,upper:number){
  const side=Math.sign(x),P=sideAt(x+side*.003),b=f.floor,l=z1-z0
  const door=Math.abs(x)<f.width/2-.02,cab=Math.abs(z0+f.length/2-.48)<.001
  const end=z0< f.doors[0]||z1>f.doors[f.doors.length-1]
  const w=door?Math.min(.565,f.doorWidth/2-.142):Math.max(0,Math.min(l-f.doorWidth-.106,end?1.19:2.34))
  const edge=cab?.322:Math.max(0,(l-w)*.5-.008)
  const low=door?.771:.805,high=door?1.73:1.764
  const start=z0+(cab?edge:0)
  if(cab){
    // The lead corner rises from the waist into the dark window band.
    // Keep the entire sweep in the painted 330 mm post ahead of the glass.
    m.patch(paint,color,(u,v)=>{
      const y=mix(lower,upper,v)
      const lead=f.code==='Km'?clamp((y-.933)/(upper-.933))**1.8:f.code==='Kl'?.25+.75*(2*v-1)**8:v**2
      return P(z0+edge*mix(lead,1,u),b+y)
    },1,18)
  }else m.sheet(paint,color,P,z0,b+low,z0+edge,b+high)
  m.sheet(paint,color,P,start,b+lower,z1,b+low)
  m.sheet(paint,color,P,start,b+high,z1,b+Math.min(upper,door?1.857:2.244))
  m.sheet(paint,color,P,z1-edge,b+low,z1,b+high)
  if(!door&&f.doors.some(d=>Math.abs(z1-d+f.doorWidth/2)<.01))
    m.sheet(paint,color,P,z1,b+1.872,z1+f.doorWidth,b+upper)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  windowBand(m,f,x,z0,z1,bronze,.642,1.923)
  if(Math.abs(z0+f.length/2-.48)>.001)return
  const P=sideAt(x+Math.sign(x)*.005)
  m.patch(paint,bronze,(u,v)=>{
    const z=mix(z0,z0+.97,u),y=.642-.296*(1-u)**2
    return P(z,f.floor+mix(y,.642,v))
  },14,1)
}
