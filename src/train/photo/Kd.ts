import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {placard} from '../printing.ts'
import {
  alloy,chrome,darkGlyph,desk,ink,led,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V
} from '../geometry.ts'

// 351017, first generation. Apertures and equipment positions are photo
// estimates relative to the 3.12 m shell. Local +X is left in a head-on view.
// https://file.alphawiki.org/fb/fb22e14d162b20d20c7e0f44d525685328379b5e9748313f848b42f00d3a6516.webp
// https://2427junction.com/61a-1bu03.jpg (opposite cab 351907, lamps on)
// https://2427junction.com/61a-1bu05.jpg (two-colour doors and fluted stainless steel)
// https://www.krri.re.kr/cubedata/COMMON/editor/attach/20230831100220_okpnqbcx.png
// 351117 shows the spacing of the ribs. Its experimental grilles are omitted.
const blue=0x184ab6,yellow=0xffdb20,seal=0x14181b,steel=0xb9bec0
const brushed:Finish=[.37,.49,.11,2]
type Mould=(depth?:number)=>Surface

function headlamp(m:CoachMesh,S:Mould,s:number,rear:boolean){
  const x=s*1.046,y=1.224
  m.round(rubber,seal,S(.026),x,y,.54,.303,.018)
  m.ring(trim,0x4a4b4b,S(.03),x,y,.491,.252,.017,.019,S(.041))
  m.round(brushed,0xe4e1d8,S(.041),x,y,.457,.218,.011)
  for(const outer of sides){
    const u=x+s*outer*.111,tail=outer===1,on=tail===rear
    const beam=tail?0xff160b:0xfff6dd
    m.round(rubber,seal,S(.047),u,y,.202,.153,.033)
    m.round(paint,tail?(on?0xe21d13:0x65101b):0xa3acac,S(.052),u,y,.179,.126,.023)
    if(on)m.sticker(pane,[tail?4:2,0,1,1],S(.084),u,y,tail?.44:.58,tail?.44:.58)
    if(m.distant){
      if(on)m.round(led,beam,S(.056),u,y,.159,.106,.018)
    }else{
      for(let i=-2;i<=2;i++)for(let j=-1;j<=1;j++){
        const a=u+i*.032,b=y+j*.038
        m.rod(on?led:trim,on?beam:tail?0x94222c:0x7e8588,S(.053)(a,b),S(.058)(a,b),.012,6)
      }
    }
  }
  if(m.detailed)for(const e of sides)for(const q of sides){
    const a=x+e*.206,b=y+q*.093
    m.rod(chrome,steel,S(.04)(a,b),S(.048)(a,b),.007,6)
  }
}

// Both arms park on the wide driving pane. The one beside the emergency
// door has a vertical blade, the outboard one follows the sloping corner.
function wipers(m:CoachMesh,S:Mould){
  for(const [x,low,high] of [[.077,.315,.321],[-.782,-.878,-1.218]]){
    const y=1.703,u=mix(low,high,.48),v=2.327
    m.rod(rubber,seal,S(.018)(x,y),S(.077)(x,y),.043,12)
    m.rod(chrome,0x767b7c,S(.077)(x,y),S(.091)(x,y),.018,8)
    for(const d of sides){
      const a=x+d*.028,b=u+d*.012
      m.tube(trim,0x222628,[S(.081)(a,y),S(.092)(mix(a,b,.28),1.82),S(.066)(b,v)],.011)
    }
    m.rod(trim,0x656868,S(.04)(u,v),S(.088)(u,v),.026,8)
    m.rod(rubber,0x111315,S(.039)(low,1.988),S(.039)(high,2.692),.014,7)
    m.rod(trim,0x696c70,S(.055)(low,1.997),S(.055)(high,2.676),.007,6)
  }
}

function apron(m:CoachMesh,z:number){
  const white=0xd3d7da
  // The sill bridges the drawbar opening. A central U-shaped cut-out and
  // two smaller outer slots expose the fittings behind the folded skirt.
  m.box(trim,0x525c65,[0,.943,z+.028],[3.12,.064,.18])
  m.box(chrome,steel,[0,.978,z-.051],[3.12,.014,.021])
  m.box(rubber,0x191d21,[0,.664,z+.248],[2.58,.508,.11])
  for(const s of sides){
    m.box(trim,0x59626a,[s*.954,.86,z+.028],[1.21,.112,.18])
    const skirt=(x:number,y:number):V=>[s*x,y,z+.071+.078*(.78-y)+.123*(x/1.38)**6]
    const fold=(a:number,b:number,l:number,t:number,r=b)=>{
      const points=[skirt(a,l),skirt(a,t),skirt(b,t),skirt(r,l)]
      m.quad(paint,white,points[0],points[1],points[2],points[3])
      m.loft(brushed,0xa1a4a7,points,points.map(([x,y,w]):V=>[x,y,w+.046]),true)
    }
    fold(0,.7,.143,.414)
    fold(.7,.82,.143,.786)
    fold(.82,1.04,.143,.576)
    fold(1.04,1.37,.143,.786,1.291)
    const side=(x:number,y:number):V=>[s*x,y,z+.83]
    m.quad(paint,white,skirt(1.291,.143),skirt(1.37,.786),side(1.37,.786),side(1.291,.143))
    m.rod(trim,0xad967b,[s*.93,.711,z+.193],[s*.93,.711,z+.075],.049,12)
    m.rod(chrome,steel,[s*.93,.711,z+.074],[s*.93,.711,z+.049],.032,10)
  }
  // Recessed automatic coupler, backing plate, latch and jumper hoses.
  m.box(trim,0x383b3b,[0,.743,z+.094],[.97,.166,.213])
  m.housing(trim,0x494a4b,[0,.756,z-.043],[.396,.308,.337],.034)
  m.housing(trim,0x666663,[0,.756,z-.221],[.431,.329,.054],.042)
  m.rod(rubber,0x131616,[0,.756,z-.243],[0,.756,z-.252],.134,16)
  m.rod(trim,0x444644,[.079,.767,z-.25],[.079,.767,z-.303],.061,9)
  m.box(trim,0x333537,[-.127,.751,z-.269],[.079,.223,.077])
  m.box(trim,0x454b4b,[0,.542,z-.141],[.313,.095,.15])
  for(const x of [-.17,.17])for(const y of [.642,.87])
    m.rod(chrome,0x8d8980,[x,y,z-.243],[x,y,z-.259],.018,6)
  m.rod(trim,0x806e58,[-.568,.667,z+.14],[-.565,.594,z-.088],.047,9)
  m.tube(rubber,0x242627,[[-.565,.594,z-.088],[-.487,.429,z-.126],[-.32,.341,z-.148],
    [-.056,.293,z-.143],[.184,.297,z-.125],[.246,.328,z-.061]],.028,9)
  m.rod(trim,0x90836f,[.129,.292,z-.137],[.266,.323,z-.072],.036,9)
  m.rod(trim,0x575244,[.265,.323,z-.072],[.265,.548,z+.09],.012)
  m.rod(rubber,seal,[1.164,.867,z-.042],[1.164,.766,z-.12],.054,10)
  m.tube(rubber,0x181b1e,[[1.164,.766,z-.12],[1.239,.55,z-.119],[1.236,.427,z-.071],
    [1.161,.367,z-.046],[.987,.346,z-.031],[.932,.386,z-.003],[.93,.71,z+.048]],.018)
}

// The leading air-conditioning unit sits between the roof antenna and
// the first shared pair of equipment boxes. Its cover has a shallow crown.
// https://train-directory.net/Photos/file/79636/ (351021, roof from above)
function cabRoof(m:CoachMesh,f:TrainSpec,g:CarSpace){
  const y=f.height,z=g.front+2.763
  const top=(x:number)=>y+.374-.16*(x/.837)**2
  for(const s of sides){
    const h=y-.021
    m.rod(rubber,seal,[s*.758,h-.044,g.front+.227],[s*.758,h+.011,g.front+.227],.056,9)
    m.rod(brushed,0xb5a58d,[s*.758,h+.011,g.front+.227],[s*.758,h+.086,g.front+.227],.052,9,.03)
    m.patch(brushed,0xa7a5a2,(u,v)=>{
      const x=(u-.5)*1.674
      return [x,mix(y-.05,top(x),v),z+s*1.292]
    },16,1)
    m.box(trim,0x53585c,[s*.834,y+.083,z],[.018,.261,2.584])
    if(!m.distant)for(let j=0;j<7;j++)
      m.box(brushed,steel,[s*.848,y+.01+j*.031,z],[.02,.012,2.586])
  }
  m.patch(brushed,0xb4b4b1,(u,v)=>{
    const x=(u-.5)*1.674
    return [x,top(x),z+(v-.5)*2.584]
  },16,1)
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,z=-f.length/2+.127,base=f.floor-.225
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const S:Mould=(depth=0)=>(x,y)=>{
    const a=Math.abs(x)/h,t=Math.max(0,(a-.914)/.086)
    const wrap=.143*(1-Math.sqrt(Math.max(0,1-t*t)))
    return [x,y,z+.026*a*a+wrap+.017*((y-1.68)/2)**2-depth]
  }
  const patch=(mat:Finish,color:number,a:number,b:number,lo:(x:number)=>number,hi:(x:number)=>number,depth=0)=>{
    const shell=S(depth)
    m.patch(mat,color,(u,v)=>{
      const x=mix(a,b,u)
      return shell(x,mix(lo(x),hi(x),v))
    },Math.max(4,Math.ceil(Math.abs(b-a)*(m.distant?11:19))),3)
  }
  const w=1.407,frame=1.456,top=2.972
  const sill=(x:number)=>1.806+.129*Math.min(1,Math.abs(x)/w)**28
  const arch=(x:number)=>cap(x)-.115-.225*(x/frame)**18
  const mast=.709
  patch(brushed,f.body,-h,h,()=>base,sill)
  // Match the roof's angular sampling so the rolled corners stay closed.
  m.patch(brushed,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI)
    return S()(x,mix(top,cap(x),v))
  },54,3)
  patch(pane,0x162842,-w,w,sill,()=>top,.004)
  patch(paint,yellow,-frame,frame,()=>.982,()=>1.65,.012)
  patch(paint,blue,-frame,frame,()=>1.65,sill,.015)
  patch(rubber,seal,-frame,frame,()=>top,arch,.011)
  const brow=(x:number)=>arch(x)-.075
  patch(paint,blue,-1.393,1.393,()=>top+.062,brow,.021)
  patch(brushed,steel,-w,w,()=>top,()=>top+.045,.031)
  patch(rubber,seal,-w,w,()=>top-.024,()=>top,.032)
  patch(rubber,seal,-w,w,x=>sill(x)-.019,x=>sill(x)+.013,.023)
  patch(chrome,steel,-w,w,x=>sill(x)-.04,x=>sill(x)-.019,.024)
  for(const s of sides){
    const edge=s*h
    // Cab numbers belong to the two end cars only. Their enamel plates
    // sit on the first window bay beside the door frame.
    const sidePlate=sideAt(edge+s*.012),position=f.doors[0]+f.doorWidth/2+.59
    m.box(trim,0x204383,[edge+s*.006,f.floor+1.67,position],[.008,.13,.433])
    m.sticker(ink,rear?placard.tailNumber:placard.number,sidePlate,position,f.floor+1.67,-s*.414,.111)
    patch(brushed,f.body,s*w,edge,sill,()=>top)
    patch(rubber,seal,s*w,s*frame,sill,()=>top,.02)
    m.patch(alloy,f.body,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [edge,y,mix(S()(edge,y)[2],g.front,u)]
    },1,5)
    if(m.detailed){
      m.patch(desk,0x393e42,(u,v)=>S(-v*.102)(s*(w+.048*v),mix(sill(w),top,u)),1,2)
      m.patch(desk,0x3b3c3d,(u,v)=>{
        const x=mix(-w,w,u)
        return S(-v*.102)(x,s<0?sill(x)-v*.048:top+v*.041)
      },48,2)
    }
    m.housing(rubber,seal,S(.03)(s*.39-.059,1.713),[.188,.04,.048],.014)
    headlamp(m,S,s,rear)
  }
  m.patch(alloy,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI),y=cap(x)
    return [x,y,mix(S()(x,y)[2],g.front,v)]
  },54,1)
  // The emergency exit is flush with the stainless fascia. Its mullion
  // divides both the glass and the illuminated upper panel.
  m.sheet(rubber,seal,S(.031),mast-.038,sill(0),mast+.038,brow(mast))
  m.sheet(brushed,0xd5d5d0,S(.038),mast-.017,sill(0),mast+.017,brow(mast))
  m.sheet(trim,0x44403b,S(.024),mast-.004,.979,mast+.004,sill(0))
  const label=(rect:Rect,mat:Finish,x:number,y:number,width:number,height:number,depth:number)=>
    m.sticker(mat,rect,S(depth),x,y,-width,height)
  for(const [x,y,w,h,key] of [[0,3.268,.665,.288,'destination'],[.977,3.267,.396,.146,'service']] as const){
    m.round(rubber,seal,S(.031),x,y,w+.039,h+.033,.023)
    label(placard[key],ink,x,y,w,h*(key==='destination'?.65:.81),.042)
  }
  // The 128 px tail-number atlas row has wider margins than the lead row.
  label(rear?placard.tailNumber:placard.number,darkGlyph,.016,1.288,rear?.909:.648,.157,.023)
  label(placard.operator,darkGlyph,.017,1.103,.919,.217,.024)
  wipers(m,S)
  apron(m,z)
  cabRoof(m,f,g)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const side=Math.sign(x),b=f.floor,len=z1-z0,mid=(z0+z1)/2
  const sheet=sideAt(x+side*.003)
  if(Math.abs(x)<f.width/2-.015){
    // The two door leaves slide independently. Reserve the entire gasket
    // and glazed opening at 0.777–1.723 m above the floor.
    const D=f.doorWidth
    const z=f.doors.find(z=>Math.abs(z-mid)<D/2)
    if(z===undefined)return
    const c=z+Math.sign(mid-z)*D/4
    const edge=Math.min(.565,D/2-.15)/2+.013
    m.sheet(paint,blue,sheet,z0,b+.015,z1,b+.663)
    m.sheet(paint,yellow,sheet,z0,b+.663,z1,b+.759)
    m.sheet(paint,yellow,sheet,z0,b+1.74,z1,b+1.864)
    for(const [a,u] of [[z0,c-edge],[c+edge,z1]])if(u>a)m.sheet(paint,yellow,sheet,a,b+.759,u,b+1.74)
    return
  }
  const crew=Math.abs(z0+f.length/2-.48)<.001
  const eave=f.height-.251
  for(const z of f.doors){
    if(Math.abs(z-z0)<f.doorWidth/2+.001&&z0>z){
      m.sheet(paint,yellow,sheet,z-f.doorWidth/2,b+1.873,z0,eave-.035)
      m.sheet(paint,blue,sheet,z-f.doorWidth/2,b-.131,z0,b-.02)
    }
  }
  if(!crew&&len>.08){
    for(const h of [.016,.29,.518,.747])m.box(brushed,steel,[x+side*.006,b+h,mid],[.016,.023,len])
    for(const y of [eave-.088,eave-.153])m.box(brushed,steel,[x+side*.004,y,mid],[.011,.015,len])
    if(Math.abs(mid)<.01)m.sticker(darkGlyph,placard.operator,sideAt(x+side*.017),mid,b+.404,-side*.80,.19)
  }
}
