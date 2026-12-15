import type { TrainSpec } from '../fleet.ts'
import {
  type CoachMesh, type Finish, type Surface, type UV, chrome, darkGlyph, ink,
  led, light, mix, paint, pane, rubber, sideAt, sides, trim,
} from '../geometry.ts'
import { placard } from '../printing.ts'
import type { CarSpace } from '../shell.ts'

// Incheon line 1, first batch. 1115 after repaint, 1101 in the workshop.
// https://image.fnnews.com/resource/media/image/2023/06/26/202306261416495360_l.jpg
// https://cdn.redaily.co.kr/news/photo/202210/4398_6809_446.jpg
// Lamp pockets and escape hatch on 1015, side proportions on 1117, before repaint.
// https://upload.wikimedia.org/wikipedia/commons/d/d1/IncheonRapidTransitCorporation-train-1021-1015.jpg
// https://img.newspim.com/news/2025/04/28/2504282019320850.jpg
const ice=0xe1edf4, blue=0x51b9ed, charcoal=0x303640, seal=0x0e141c
type Edge=number|((x:number)=>number)

// In both ITC elevations x runs left to right as seen from the platform,
// y is relative to the floor. The curved cards keep the text on the glass.
export function incheon(m:CoachMesh,f:TrainSpec,g:CarSpace,depth:(x:number,y:number)=>number){
  const h=g.half, z=-f.length/2
  const S=(d=0):Surface=>(x,y)=>[-x,f.floor+y,z+depth(x,y)-d]
  const cap=(x:number)=>g.eave-f.floor+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  function panel(mat:Finish,c:number,a:number,b:number,lo:Edge,hi:Edge,d=0,nu=12,nv=1){
    const p=S(d)
    m.patch(mat,c,(u,v)=>{
      const x=mix(a,b,u)
      return p(x,mix(typeof lo==='number'?lo:lo(x),typeof hi==='number'?hi:hi(x),v))
    },m.detailed?nu:Math.max(1,Math.ceil(nu*.6)),nv)
  }
  function close(c:number,bottom:number,sideColor:(y:number)=>number=()=>c,split=0){
    for(const s of sides){
      for(const [a,b] of [[bottom,split],[split,g.eave-f.floor]]){
        m.patch(paint,sideColor((a+b)/2),(u,v)=>{
          const y=mix(a,b,v)
          return [-s*h,y+f.floor,mix(z+depth(s*h,y),g.front,u)]
        },1,9)
      }
    }
    for(const top of [false,true])m.patch(top?paint:trim,top?c:0x343c44,(u,v)=>{
      const x=h*Math.sin(Math.PI*(u-.5)), y=top?cap(x):bottom
      return [-x,f.floor+y,mix(z+depth(x,y),g.front,v)]
    },48,1)
  }
  function label(name:string,x:number,y:number,w:number,h:number,mat:Finish=ink,d=.021){
    const [u,v,du,dv]=placard[name],p=S(d),n=m.detailed?10:6
    // The trailing number lives in a shorter atlas slot. Crop its blank sides
    // so the four digits keep the same proportions at either end of the set.
    const width=name==='tailNumber'?du*dv/placard.number[3]:du
    for(let i=0;i<n;i++)m.sticker(mat,[u+(du-width)/2+width*i/n,v,width/n,dv],p,x+w*((i+.5)/n-.5),y,w/n,h)
  }
  function badge(y:number,size:number,d:number){
    const p=S(d)
    const shape=(color:number,xy:UV[])=>m.fill(paint,color,p,xy.map(([a,b])=>[a*size,y+b*size]))
    shape(0x63b921,[[.03,.48],[.22,.42],[.36,.28],[.12,.31]])
    shape(0xee351d,[[-.38,.24],[-.05,.24],[-.05,-.09],[-.38,-.18]])
    shape(0xfb7617,[[-.05,.24],[.26,.24],[.24,-.015],[-.05,-.09]])
    shape(0x0b9aeb,[[-.09,-.15],[.39,-.042],[.31,-.25],[.15,-.39],[-.09,-.51]])
  }
  return {S,cap,panel,close,label,badge}
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half, edge=1.256, jamb=.548
  const {S,cap,panel,close,label,badge}=incheon(m,f,g,(x,y)=>{
    const q=x/h
    return .052+.146*q*q+.204*q**8+(.066*(y-.54)**2+.47*Math.max(0,-y-.47)**2)*(1-.85*q**4)
  })
  // The painted corners wrap around a separate charcoal windscreen surround.
  const bottom=(x:number)=>.734+.208*(x/edge)**6
  const brow=(x:number)=>2.395-.097*(x/edge)**2-.081*(x/edge)**10
  const low=(x:number)=>bottom(x)+.086+.071*(x/edge)**10
  const high=(x:number)=>1.965-.055*(x/edge)**2
  const lip=(x:number)=>-.167+.044*(x/h)**4
  const sill=(x:number)=>-.837+.134*(x/h)**2+.366*(x/h)**10
  close(ice,-.225,y=>y>.687?blue:ice,.687)
  for(const d of sides){
    const cut=(x:number)=>mix(bottom(edge),.687,(Math.abs(x)-edge)/(h-edge))
    panel(paint,ice,d*edge,d*h,lip,cut,0,8,5)
    panel(paint,blue,d*edge,d*h,cut,cap,0,8,8)
    panel(paint,ice,d*.373,d*edge,lip,bottom,0,18,6)
    // Rounded underlip and a real recess around the automatic coupler.
    panel(paint,ice,d*.373,d*h,sill,lip,0,30,10)
    m.patch(paint,ice,(u,v)=>{
      const y=mix(sill(h),-.225,v)
      return [-h*d,f.floor+y,mix(S()(h,y)[2],g.front,u)]
    },1,2)
    panel(trim,0x576370,d*.373,d*h,x=>lip(x)-.006,lip,.004,22)
    m.patch(paint,ice,(u,v)=>{
      const x=d*mix(.373,h,u)
      const [px,py,pz]=S()(x,sill(x))
      return [px,mix(py,f.floor-.225,v),mix(pz,g.front,v)]
    },18,1)
    const edgeAt=(y:number)=>S()(d*.373,y)
    m.quad(trim,seal,edgeAt(-.583),edgeAt(.009),S(-.16)(d*.373,.009),S(-.16)(d*.373,-.583))
  }
  const arch=(x:number)=>.126-.117*(x/.373)**4
  panel(paint,ice,-.373,.373,arch,bottom,0,16,4)
  panel(rubber,seal,-.373,.373,-.583,arch,-.16,14)
  panel(paint,ice,-.373,.373,sill,-.583,0,12,5)
  panel(trim,seal,-.373,.373,-.586,-.58,.005,12)
  m.patch(trim,seal,(u,v)=>S(-.16*v)(mix(-.373,.373,u),-.583),12,1)
  m.patch(paint,ice,(u,v)=>{
    const x=mix(-.373,.373,u),[px,py,pz]=S()(x,sill(x))
    return [px,mix(py,f.floor-.225,v),mix(pz,g.front,v)]
  },12,1)
  m.patch(trim,seal,(u,v)=>{const x=mix(-.373,.373,u);return S(-.16*v)(x,arch(x))},16,1)
  panel(paint,charcoal,-edge,edge,bottom,low,0,52,2)
  panel(paint,charcoal,-edge,edge,high,cap,0,52,4)
  panel(trim,seal,-edge,edge,high,brow,.009,52,3)
  // A slim emergency window to the right of the main screen. Leave the
  // opening transparent all the way through the driver's sight line.
  for(const [a,b] of [[-edge,jamb],[jamb,edge]]){
    const l=a===-edge?a+.096:a+.046,r=b===edge?b-.096:b-.046
    const roll=(x:number)=>.078*Math.max(0,1-Math.min(x-l,r-x)/.12)**2
    const lo=(x:number)=>low(x)+roll(x),hi=(x:number)=>high(x)-roll(x)
    panel(trim,seal,a,l,low,high,.001,3,7)
    panel(trim,seal,r,b,low,high,.001,3,7)
    const n=a<0?32:16
    panel(trim,seal,l,r,low,lo,0,n)
    panel(trim,seal,l,r,hi,high,0,n)
    panel(pane,0x172e40,l,r,lo,hi,0,n,7)
    panel(rubber,0x090f15,l,r,x=>lo(x)-.025,lo,.008,n)
    panel(rubber,0x090f15,l,r,hi,x=>hi(x)+.021,.011,n)
  }
  panel(rubber,0x0b1017,jamb-.009,jamb+.009,.002,brow,.016,1,14)
  panel(rubber,0x202634,1.193,1.203,.002,bottom,.014,1,8)
  panel(trim,0x2c3944,jamb,1.2,.002,.011,.009,14)
  label('destination',-.052,2.155,.76,.176)
  label('service',.858,2.108,.428,.154)
  badge(.422,.402,.018)
  label(rear?'tailNumber':'number',-.888,.061,.479,.147,darkGlyph,.016)
  // Asymmetric lamp bowls, separate outer projector and inboard red marker.
  for(const d of sides){
    const outline:UV[]=[[.602,.282],[.613,.352],[.666,.46],[.762,.559],[.9,.64],[1.011,.665],
      [1.095,.639],[1.143,.563],[1.157,.458],[1.143,.329],[1.101,.264],[1.017,.222],
      [.87,.204],[.697,.21],[.63,.234]]
    const curve=m.detailed?outline.flatMap(([x,y],i)=>{
      const [a,b]=outline[(i+1)%outline.length]
      return [.25,.75].map(t=>[mix(x,a,t),mix(y,b,t)])
    }):outline
    const rim=(k:number,t:number)=>curve.map(([x,y])=>S(t)(d*(.9+k*(x-.9)),.42+k*(y-.42)))
    m.loft(rubber,seal,rim(1.04,.002),rim(.97,.023),true)
    const points=rim(.97,.023),center=S(.024)(.9*d,.42)
    points.forEach((p,i)=>m.quad(trim,0x161a1e,center,p,points[(i+1)%points.length],points[(i+1)%points.length]))
    const x=.97*d
    m.ring(chrome,0xabb5bf,S(.038),x,.445,.218,.218,.109,.023,S(.05))
    m.round(trim,0x82878c,S(.05),x,.445,.173,.173,.086)
    m.round(rear?trim:light,rear?0x52565b:0xfff9df,S(.057),x,.445,.131,.131,.065)
    m.round(chrome,0x42474c,S(.036),.757*d,.353,.108,.108,.054)
    m.round(rear?led:trim,rear?0xff1c11:0x5e1c1e,S(.042),.757*d,.353,.077,.077,.038)
  }
  const pivot=S(.071)(-.547,.717),joint=S(.047)(.051,1.021)
  m.rod(trim,0x192026,S()(-.547,.717),pivot,.038,10)
  m.rod(chrome,0x818996,pivot,S(.08)(-.547,.717),.015)
  m.rod(rubber,seal,pivot,joint,.014)
  m.tube(trim,seal,[-.354,-.16,.051,.26,.445].map(x=>S(.043)(x,1.019+.032*x)),.014)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const p=sideAt(x+Math.sign(x)*.004),b=f.floor
  m.sheet(paint,0x91d1ee,p,z0,b+.438,z1,b+.667)
  m.sheet(paint,0x166ab2,p,z0,b+.667,z1,b+.713)
  if(Math.abs(x)>f.width/2-.01&&z1-z0>1.84){
    for(const y of [.092,.248])m.sheet(trim,0x99a5ae,p,z0,b+y,z1,b+y+.014)
  }
}
