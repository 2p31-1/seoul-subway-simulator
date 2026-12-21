import {metroWorktop} from './line2-controls.ts'
import {CanvasTexture,Group,Mesh,MeshBasicMaterial,MeshLambertMaterial,PlaneGeometry,SRGBColorSpace} from 'three'
import type {CabDisplay} from '../seoul/dispatch.ts'
import {runCard,trafficDisplay} from './metro-display.ts'
import {type CoachMesh,board,chrome,control,desk,flatAt,light,monitor,rail,rubber,sides,topAt,trim,upholstery,type V,type Surface} from './geometry.ts'
import {placard,screen} from './printing.ts'

const black=0x15191e,steel=0xb1b5b7
const panel={cctv:[-.838,.412,-.56],pressure:[-.423,.419,0],speed:[-.043,.334,0],
  lamps:[.253,.253,0],consist:[.566,.368,.21],map:[.956,.403,.53],sheet:[1.266,.197,.71]} as const
type Name=keyof typeof panel

// Left and right consoles wrap around the seat. Both the rendered video plane
// and its bezel use the same surface, including the slope of the fascia.
export function fascia(x:number,b:number,z:number,key:Name,depth=0,six=false,two=false):Surface{
  // Line 6's overhead location tablet has its own stand. The original
  // desk carries a paper card to the right of the air gauges.
  if(six&&key==='map')return (u,v)=>[x+.931+u*.76,b+1.226+v*.73,z+.786+.264*u-.082*v+depth]
  if(six&&key==='sheet')return (u,v)=>[x+.86+u,b+.875+v,z+.834+.467*u-.45*v+depth]
  // The clip sits forward of the location monitor. Rotate the
  // paper toward the driver's eye independently of the deeper CRT housing.
  if(two&&key==='sheet')return (u,v)=>[x+1.278+u,b+.849+v,z+1.055+.899*u-.286*v+depth]
  const [center,width,slope]=panel[key]
  const dz=key==='sheet'?.291:key==='map'?.08:0
  const tilt=key==='sheet'?.48:.358
  return (u,v)=>[x+center+u,b+(key==='sheet'?.863:.918)+v,
    z+.658+dz+Math.abs(slope)*width/2+slope*u-tilt*v+depth]
}

export function mountPlane(g:PlaneGeometry,surface:Surface,w:number,h:number){
  const p=g.getAttribute('position')
  for(let i=0;i<4;i++)p.setXYZ(i,...surface(i%2?w/2:-w/2,i<2?h/2:-h/2))
  p.needsUpdate=true
  g.computeVertexNormals()
  g.computeBoundingSphere()
}

// Four illuminated selector windows share the TGIS's live state. Keep the
// lenses below the retaining screws and above the upper row of push buttons.
export function selectorWindows(m:CoachMesh,plate:(depth:number)=>Surface){
  m.round(rubber,black,plate(.009),0,.126,.202,.036,.003)
  m.ring(rail,steel,plate(.01),0,.126,.202,.036,.003,.002,plate(.012))
  m.sticker(monitor,screen.changeover,plate(.013),0,.126,.196,.031)
}

// The barrels project straight toward the driver. Aligning their lenses with
// the sloping sheet metal instead cuts off the top of each illuminated button.
export function indicatorBank(m:CoachMesh,plate:(depth:number)=>Surface,compact=false){
  for(let i=0;i<6;i++){
    const u=(i%3-1)*(compact?.068:.072),v=(i<3?.081:-.034)*(compact?.9:1)
    const r=(i===0||i===2?.025:.018)*(compact?.89:1)
    m.rod(control,0x151719,plate(.003)(u,v),plate(.025)(u,v),r+.006,24)
    m.rod(rail,steel,plate(.025)(u,v),plate(.03)(u,v),r+.003,24)
    const [cx,cy,cz]=plate(.035)(u,v)
    m.rod(rubber,black,plate(.03)(u,v),[cx,cy,cz],r,24)
    m.sticker(monitor,screen['indicator'+i],flatAt(cz+.0015),cx,cy,r*1.89,r*1.89)
    if(i>3){
      m.ring(rail,0xa1a2a1,plate(.031),u,v,.052,.052,.007,.004)
      for(const d of sides)m.rod(rail,steel,plate(.032)(u+d*.023,v-.021),plate(.032)(u+d*.023,v+.021),.003,7)
    }
    m.sticker(board,placard['switch'+i],plate(.012),u,v-(compact?.047:.052),.064,.036)
  }
}

// A slow-changing location screen and a clipped paper timetable share their
// own small texture. No full dashboard upload is needed for the clock tick.
export class RouteMonitor {
  private canvas=document.createElement('canvas')
  private map:CanvasTexture
  private material:MeshBasicMaterial
  private card:MeshLambertMaterial
  private views:Mesh[]=[]
  private key=''
  constructor(parent:Group,x:number,b:number,z:number,six:boolean,two=false){
    this.canvas.width=1200;this.canvas.height=594
    this.map=new CanvasTexture(this.canvas)
    this.map.colorSpace=SRGBColorSpace;this.map.anisotropy=4
    this.material=new MeshBasicMaterial({map:this.map,toneMapped:false})
    // A paper timetable catches daylight from the side window. The small
    // reading lamp keeps the same printed ink legible in tunnels and at night.
    this.card=new MeshLambertMaterial({map:this.map,color:0xeae9e4,
      emissiveMap:this.map,emissive:0x827b71,toneMapped:false})
    for(const name of ['map','sheet'] as const){
      const paper=name==='sheet',g=new PlaneGeometry()
      mountPlane(g,fascia(x,b,z,name,.025,six,two),paper?two?.192:.178:.366,paper?.368:.251)
      const uv=g.getAttribute('uv')
      for(let i=0;i<4;i++)uv.setX(i,(paper?896+304*uv.getX(i):896*uv.getX(i))/1200)
      const m=new Mesh(g,paper?this.card:this.material)
      parent.add(m);this.views.push(m)
    }
  }
  update(code:string,data:CabDisplay,next:string){
    const key=[data.now,next,data.number,data.others.length].join('|')
    if(this.key===key)return
    this.key=key
    const p=this.canvas.getContext('2d')!
    p.save()
    p.beginPath();p.rect(0,0,896,594);p.clip()
    trafficDisplay(p,code,data)
    p.restore()
    p.save();p.translate(896,0)
    runCard(p,data,next,code)
    p.restore()
    this.map.needsUpdate=true
  }
  /** The screen goes dark with the mains, and so does the reading lamp. */
  setPower(mains:number){
    this.material.color.setScalar(mains)
    this.card.emissive.setHex(0x827b71).multiplyScalar(mains)
  }
  dispose(){
    for(const v of this.views){v.removeFromParent();v.geometry.dispose()}
    this.material.dispose();this.card.dispose();this.map.dispose()
  }
}

export function metroConsole(m:CoachMesh,x:number,b:number,z:number,code:string){
  const six=code==='K6',two=code==='K2'
  const face=(key:Name,d=0)=>fascia(x,b,z,key,d,six,two)
  const gauges=six?'consist':'pressure'
  if(six){
    m.rod(rail,black,[x+.917,b+.713,z+.62],[x+.917,b+1.23,z+.686],.035,12)
    m.box(control,0x283239,[x+.917,b+1.234,z+.696],[.144,.145,.089])
  }
  const bolt=(s:Surface,u:number,v:number,r=.004)=>{
    const [a,h,t]=s(u,v)
    m.rod(chrome,steel,[a,h,t],[a,h,t+.004],r,7)
    m.rod(rubber,black,[a-r*.65,h,t+.004],[a+r*.65,h,t+.004],.0007,4)
  }
  for(const key of Object.keys(panel) as Name[]){
    const w=two&&key==='sheet'?.212:panel[key][1],h=key==='sheet'?.405:.323,f=face(key)
    const frame=(s:Surface)=>[s(-w/2,h/2),s(w/2,h/2),s(w/2,-h/2),s(-w/2,-h/2)]
    const back=frame(f).map(([a,y,t]):V=>[a,y,six&&key==='map'?t-.046:z+.472])
    m.loft(desk,0x30343a,frame(f),back,true)
    m.round(control,two?0x343739:0x1c2025,f,0,0,w,h,.009)
    if(two&&key!=='sheet'){
      // Rolled threshold below the windscreen and the thin silver
      // edging around the removable metal instrument plates.
      m.rod(control,0x333535,face(key,.014)(-w/2,h/2),face(key,.014)(w/2,h/2),.012,14)
      m.rod(rail,0x888681,face(key,.008)(-w/2,-h/2),face(key,.008)(w/2,-h/2),.004,9)
    }
    m.ring(trim,0x53585e,face(key,.003),0,0,w-.004,h-.004,.007,.004,face(key,.008))
    for(const i of sides)for(const j of sides)bolt(face(key,.009),i*(w/2-.015),j*(h/2-.014))
    if(key==='lamps'||key===gauges)continue
    if(key==='sheet'){
      m.round(board,0xb6b6ad,face(key,.022),0,0,two?.198:.184,.376,.002)
      if(two){
        m.round(trim,0x606365,face(key,.027),0,.186,.122,.021,.003)
        for(const d of sides){
          m.rod(rail,steel,face(key,.033)(d*.044,.188),face(key,.034)(d*.044,.177),.004,8)
          m.rod(rail,steel,face(key,.03)(d*.075,-.187),face(key,.03)(d*.097,-.167),.002,8)
        }
      }
      m.rod(chrome,steel,face(key,.029)(-.05,.186),face(key,.029)(.05,.186),.009,10)
      continue
    }
    if(two&&key==='map'){
      // Recessed barrel lock in the tablet's right border.
      const a=face(key,.003)(.192,-.098),q=face(key,.017)(.192,-.098)
      m.rod(rail,steel,a,q,.008,12)
      m.rod(trim,black,q,face(key,.018)(.192,-.098),.004,10)
    }
    const width=key==='cctv'?.368:key==='map'?.366:w-.043,height=key==='cctv'?.23:.251
    m.ring(rail,0x53585b,face(key,.008),0,0,width+.023,height+.025,.005,.009,face(key,.018))
    m.ring(rubber,0x090e11,face(key,.018),0,0,width+.008,height+.009,.004,.007,face(key,.021))
    if(key==='speed'||key==='consist'||key==='pressure')
      m.sticker(monitor,screen[key==='speed'?key:'consist'],face(key,.025),0,0,width,height)
    m.rod(light,key==='speed'?0xe5ac39:0x51ae75,f(w/2-.027,.142),face(key,.011)(w/2-.027,.142),.004,9)
  }
  const meter=(u:number,v:number,r:number,a:number)=>face(gauges,v)(u+r*Math.cos(a),.044+r*Math.sin(a))
  for(const i of [-1,0,1]){
    const u=i*(six?.122:.131)
    m.rod(trim,black,meter(u,.008,0,0),meter(u,.048,0,0),.064,32)
    m.rod(chrome,steel,meter(u,.047,0,0),meter(u,.056,0,0),.058,32)
    const [cx,cy,cz]=meter(u,.058,0,0)
    m.sticker(monitor,screen['dial'+(i+1)],flatAt(cz),cx,cy,.109,.109)
    m.ring(chrome,steel,flatAt(cz+.001),cx,cy,.118,.118,.058,.006)
    if(two){
      m.ring(rail,0xa9a89e,flatAt(cz+.002),cx,cy,.123,.123,.061,.004,flatAt(cz+.004))
      for(const d of sides)bolt(flatAt(cz+.003),cx+d*.056,cy,.002)
    }
  }
  const lamp=(key:Name,u:number,v:number,r:number,c:number,on:boolean)=>{
    m.rod(trim,0x424747,face(key,.002)(u,v),face(key,.024)(u,v),r+.005,18)
    m.rod(chrome,steel,face(key,.024)(u,v),face(key,.028)(u,v),r+.002,18)
    m.rod(on?light:control,c,face(key,.028)(u,v),face(key,.036)(u,v),r,18)
  }
  for(const side of sides){
    const u=side*(two?.109:.137)
    lamp(gauges,u,-.081,two?.016:.023,two?0xe8ae2b:0xf7ba33,true)
    if(two){
      m.ring(rail,steel,face(gauges,.021),u,-.081,.057,.064,.006,.004)
      for(let j=0;j<3;j++)lamp(gauges,side*.168,-.114+.032*j,.007,[0x7e3430,0x39835e,0x453633][j],false)
    }
  }
  m.round(rubber,0x07090a,face(gauges,.014),0,-.081,.133,.057,.008)
  m.sticker(monitor,screen.speedReadout,face(gauges,.016),0,-.081,.12,.045)
  if(code==='K4')selectorWindows(m,d=>face('lamps',d))
  if(two)indicatorBank(m,d=>face('lamps',d))
  else for(let i=0;i<6;i++){
    const u=(i%3-1)*.072,v=i<3?.081:-.034
    lamp('lamps',u,v,i===1||i>=3?.015:.023,[0x861d1b,0x20aa72,0x7f201b,0x29ad76,0xe9ae2a,0xecb836][i],i>=3)
    m.sticker(board,placard['switch'+i],face('lamps',.012),u,v-.052,.064,.023)
  }
  for(let i=-5;i<=5;i++)m.round(light,0x74b785,face('cctv',.023),i*.029,.132,.022,.01,.002)
  // Continuous worktop under the two return wings and the horizontal bank
  // of guarded toggles and pushbuttons below the instrument panel.
  for(const side of sides){
    const v=x+side*.828
    m.housing(desk,0x272c2d,[v,b+.365,z+.748],[.435,.603,.415],.024)
    m.box(trim,0x171b22,[v,b+.407,z+.96],[.388,.337,.015])
    for(let j=0;j<9;j++)m.box(rail,0x5f6468,[v,b+.329+j*.024,z+.971],[.312,.009,.009])
    for(let j=0;j<5;j++)m.box(control,0x0f1217,[v-.137+j*.067,b+.241,z+.971],[.04,.043,.03])
  }
  m.housing(desk,0x24262c,[x+.041,b+.639,z+.858],[2.147,.148,.414],.02,'y')
  m.housing(control,0x15181e,[x+.012,b+.715,z+.886],[1.914,.013,.318],.006,'y')
  if(two){
    // Chamfered edge and support under the right return. The tilted
    // timetable clamps to this wing rather than hovering over the floor.
    const outer=face('sheet')
    const a=outer(-.096,-.201),v=outer(.096,-.201)
    m.quad(desk,0x35373b,[x+.971,b+.67,z+.818],a,v,[x+.971,b+.67,z+1.034])
    m.rod(control,0x3f4240,[x+.971,b+.642,z+1.034],v,.009,9)
    metroWorktop(m,x,b,z)
  }
  else{
    m.box(chrome,steel,[x-.019,b+.726,z+.883],[.102,.009,.254])
    m.box(rubber,black,[x-.019,b+.733,z+.883],[.074,.007,.235])
    for(let i=0;i<9;i++)m.box(board,0xbcbba7,[x+.025,b+.732,z+.787+i*.023],[.009,.002,.003])
    for(let i=0;i<7;i++)for(let j=0;j<2;j++){
      const a=x-.617+.065*i,t=z+.823+.092*j
      m.rod(chrome,steel,[a,b+.717,t],[a,b+.748,t],.022,14)
      m.rod(control,[0x272832,0x8e2224,0x246e47,0xe1ac32][(i+3*j)%4],[a,b+.748,t],[a,b+.758,t],.018,14)
      m.box(board,0xd2d1cb,[a,b+.725,t+.034],[.041,.003,.013])
    }
    m.sticker(board,placard.cabStrip,topAt(b+.724),x+.375,z+.887,.465,-.133)
    for(let i=0;i<8;i++){
      const a=x+.171+i*.058
      m.rod(chrome,steel,[a,b+.726,z+.887],[a,b+.744,z+.887],.017,9)
      m.rod(trim,i===5?0xc5281c:0x383e44,[a,b+.743,z+.887],[a,b+.781,z+.904],.01,10)
    }
    for(let i=0;i<4;i++)for(let j=0;j<3;j++)
      m.box(control,0x48505a,[x-.883+i*.049,b+.734,z+.83+j*.066],[.044,.024,.058])
    m.rod(rail,steel,[x+.708,b+.724,z+.926],[x+.708,b+.756,z+.926],.048,16)
    m.rod(control,0x8a1e24,[x+.708,b+.75,z+.926],[x+.708,b+.788,z+.926],.036,16)
  }
  m.box(desk,black,[x,b+.235,z+1.55],[.332,.445,.359])
  m.housing(upholstery,0x326684,[x,b+.478,z+1.536],[.503,.091,.47],.041)
  m.housing(upholstery,0x326684,[x,b+.824,z+1.876],[.51,.694,.098],.045)
}
