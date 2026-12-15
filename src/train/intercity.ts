import {BufferGeometry,DoubleSide,Group,Mesh,MeshStandardMaterial,Vector3} from 'three'
import {CoachMesh,alloy,along,mix,flatAt,led,light,monitor,paint,rail,rubber,sideAt,sides,trim,window,type Finish,type UV,type V} from './geometry.ts'
import {classicCars} from './conventional.ts'
import {emuCars} from './emu-ktx.ts'

export type IntercityKind='ktx'|'sancheon'|'eum'|'cheongryong'|'mugunghwa'|'itx'
export interface IntercityCar {
  length:number
  build:(m:Railcar)=>void
  reverse?:boolean
}

const chassis=0x32383c,tyre=0x484849
/** Background stock. Railhead datum, -Z forward. No coach-specific textures. */
export class Railcar extends CoachMesh {
  constructor(){super(false,false)}

  // Keep the packed body stream only. In these cars glazing is opaque and no
  // atlas is needed. Forward lamps are distinguished from other lit surfaces.
  override quad(f:Finish,c:number,a:V,b:V,d:V,e:V,uv?:UV[],normals?:V[],weights?:number[]){
    const surface=f===monitor?interiorLight:f===window?glazing:f
    super.quad(surface,c,a,b,d,e,uv,normals,weights)
  }

  body(z0:number,z1:number,width:number,height:number,color:number,bottom=.96){
    const h=width/2
    const cross:UV[]=[[-h+.16,bottom],[h-.16,bottom],[h,bottom+.24],[h,height-.46],
      [h-.09,height-.235],[h-.29,height-.078],[h-.65,height-.02],[0,height],
      [.65-h,height-.02],[.29-h,height-.078],[.09-h,height-.235],[-h,height-.46],[-h,bottom+.24]]
    const ring=(z:number)=>cross.map(([x,y]):V=>[x,y,z])
    this.loft(paint,color,ring(z0),ring(z1),true)
    for(const z of [z0,z1])this.fill(paint,color,flatAt(z),cross)
  }

  bogie(z:number){
    this.box(rubber,chassis,[0,.646,z],[2.29,.4,2.64])
    for(const d of sides){
      const axle=z+d*1.05
      for(const s of sides){
        this.rod(alloy,tyre,[s*.684,.43,axle],[s*.817,.43,axle],.43,12)
        this.box(trim,0x51565a,[s*1.179,.487,axle],[.19,.233,.354])
      }
    }
    for(const s of sides){
      this.box(alloy,0x43484b,[s*1.154,.604,z],[.107,.207,2.39])
      this.box(rubber,0x282c31,[s*1.068,.843,z],[.375,.296,.691])
    }
  }

  pantograph(z:number,dir=1,base=3.65){
    const point=(x:number,y:number,d:number):V=>[x,y,z+dir*d]
    // Match the contact wire in scene/catenary.ts on the game's shared
    // corridors. This is the model railhead datum, not a surveyed wire height.
    const wire=4.6,low=base+.2,hinge=wire-.064,knee=(low+hinge)*.5
    this.box(trim,0x50555a,point(0,base+.054,0),[1.41,.108,1.72])
    for(const s of sides){
      this.rod(rubber,0x5b4234,point(s*.394,base+.079,-.45),point(s*.394,low,-.45),.09,6)
      this.rod(trim,chassis,point(s*.394,low,-.45),point(s*.14,knee,.85),.044,5)
      this.rod(trim,chassis,point(s*.14,knee,.85),point(s*.34,hinge,-.23),.031,5)
      this.box(trim,chassis,point(s*.34,hinge+.01,-.23),[.04,.045,.372])
      this.box(rail,tyre,point(0,wire-.019,s*.165-.23),[1.588,.038,.053])
    }
  }
}

const glazing:Finish=[.18,.24,.025,0],interiorLight:Finish=[.4,.03,1.5,0]

// KORAIL consist totals, 388 m and 201 m. The 18.7 m articulated pitch and
// 22.7 m power car leave 21.7 m for each end trailer (model allocation).
// https://info.korail.com/info/contents.do?key=847
// https://www.codil.or.kr/filebank/original/MA/OTKCMA160154/OTKCMA160154.pdf#page=95
function express(san:boolean):IntercityCar[]{
  const power=(m:Railcar)=>powerCar(m,san)
  const end=(m:Railcar)=>trailer(m,san,true,false)
  const normal=(m:Railcar)=>trailer(m,san,false,false)
  const premium=(m:Railcar)=>trailer(m,san,false,true)
  // A Jacobs bogie belongs to the front of each trailer in its local
  // orientation. The two reversed half-sets meet at one extra shared bogie.
  const centre=(m:Railcar)=>{normal(m);m.bogie(9.35)}
  const middle=san?6:16
  return [
    {length:22.7,build:power},{length:21.7,build:end},
    ...Array.from({length:middle},(_,i)=>({
      length:18.7,build:i===middle/2-1?centre:(san?i===1:i<3)?premium:normal,reverse:i>=middle/2
    })),
    {length:21.7,build:end,reverse:true},{length:22.7,build:power,reverse:true}
  ]
}

const stock:Record<IntercityKind,IntercityCar[]>={ktx:express(false),sancheon:express(true),...classicCars,...emuCars}
const lengths=new Map<IntercityKind,readonly number[]>()
export function intercityLengths(kind:IntercityKind):readonly number[]{
  let list=lengths.get(kind)
  if(!list){
    list=Object.freeze(stock[kind].map(car=>car.length))
    lengths.set(kind,list)
  }
  return list
}

function finish(rear:boolean){
  const material=new MeshStandardMaterial({vertexColors:true,side:DoubleSide})
  material.name=rear?'intercity rear':'intercity'
  material.onBeforeCompile=shader=>{
    shader.vertexShader='attribute vec4 railFinish; varying vec3 vStock;\n'+shader.vertexShader.replace(
      '#include <begin_vertex>',`#include <begin_vertex>
        vStock=railFinish.xyz;
        ${rear?'if(vStock.z>60. && (vStock.z<100. || position.y>3.35))vStock.z=-1.;':''}
      `)
    shader.fragmentShader='varying vec3 vStock;\n'+shader.fragmentShader
      .replace('#include <roughnessmap_fragment>','#include <roughnessmap_fragment>\n roughnessFactor=vStock.x/255.;')
      .replace('#include <metalnessmap_fragment>','#include <metalnessmap_fragment>\n metalnessFactor=vStock.y/255.;')
      .replace('#include <color_fragment>',`#include <color_fragment>
        ${rear?'if(vStock.z>60.)diffuseColor.rgb=vec3(.94,.01,.003);else if(vStock.z<0.)diffuseColor.rgb=vec3(.08,.095,.1);':''}
        if(vStock.z>40.)totalEmissiveRadiance=diffuseColor.rgb*(vStock.z>100.?1.:vStock.z>60.?.5:.3);
      `)
  }
  material.customProgramCacheKey=()=>rear?'intercity-rear':'intercity'
  return material
}

type Shared={users:number,meshes:Map<IntercityCar['build'],BufferGeometry>,materials:MeshStandardMaterial[]}
const pool=new Map<IntercityKind,Shared>()
export function makeIntercity(kind:IntercityKind){
  let shared=pool.get(kind)
  if(!shared){
    shared={users:0,meshes:new Map(),materials:[finish(false),finish(true)]}
    pool.set(kind,shared)
  }
  const model=shared
  const cars=stock[kind].map(({build,reverse},i)=>{
    let geometry=model.meshes.get(build)
    if(!geometry){
      const frame=new Railcar()
      build(frame)
      const mat=model.materials[0]
      const body=frame.build({body:mat,glass:mat,atlas:mat,screen:mat},kind)
      geometry=(body.children[0] as Mesh<BufferGeometry>).geometry
      geometry.deleteAttribute('railSlide')
      geometry.deleteAttribute('uv')
      model.meshes.set(build,geometry)
    }
    const car=new Group(),mesh=new Mesh(geometry,model.materials[reverse?1:0])
    car.name=kind+' / '+(i+1)
    if(reverse)mesh.rotation.y=Math.PI
    mesh.receiveShadow=true
    car.add(mesh)
    return car
  })
  model.users++
  let disposed=false
  return {cars,lengths:intercityLengths(kind),dispose(){
    if(disposed)return
    disposed=true
    for(const car of cars)car.removeFromParent()
    if(--model.users===0){
      for(const mesh of model.meshes.values())mesh.dispose()
      for(const material of model.materials)material.dispose()
      pool.delete(kind)
    }
  }}
}

const white=0xe0e3e4,azure=0x224aa5,indigo=0x3c468d,band=0x1c3b71,grey=0x7e868c,glass=0x1f3543
// Power car sections from tip to power room, measured from the railhead.
// Contours, livery breaks and window positions are visual approximations.
// https://info.korail.com/info/contents.do?key=1503
// https://info.korail.com/info/contents.do?key=1504
// https://commons.wikimedia.org/wiki/File:KTX_Engine.JPG
// https://commons.wikimedia.org/wiki/File:KTX-I_2019-12-01.jpg
// Rear views show one marker per housing. The outer KTX-I bulb and
// upper Sancheon bulb use led, the other forward bulbs use light.
// https://commons.wikimedia.org/wiki/File:Korail_ktx_sancheon_17.jpg
// https://info.korail.com/crosseditor_u/binary/images/000001/KTX_SANCHEON.jpg
type Section=[distance:number,half:number,bottom:number,top:number,belt:number]
const original:Section[]=[
  [0,.22,1.06,1.237,1.12],[.165,.638,.862,1.404,1.1],[.475,.875,.663,1.605,1.085],
  [.9,1.029,.518,1.862,1.078],[1.38,1.137,.385,2.128,1.077],[1.91,1.234,.336,2.354,1.079],
  [2.62,1.326,.32,2.603,1.084],[3.48,1.38,.341,2.825,1.103],[4.08,1.405,.68,2.932,1.135],
  [4.32,1.405,.951,2.973,1.15],[5.2,1.405,.96,3.55,1.15],[5.72,1.405,.96,3.852,1.15],
  [6.21,1.405,.96,4.005,1.15],[6.79,1.405,.96,4.06,1.15],[7.82,1.405,.96,4.06,1.15]
]
const sancheon:Section[]=[
  [0,.18,1.03,1.573,1.183],[.117,.625,.808,1.799,1.148],[.43,.939,.513,2.051,1.139],
  [.88,1.136,.355,2.348,1.118],[1.29,1.251,.29,2.584,1.106],[1.823,1.362,.272,2.837,1.097],
  [2.32,1.417,.311,2.97,1.114],[2.72,1.453,.405,3.036,1.129],[3.61,1.479,.958,3.559,1.158],
  [4.45,1.485,.96,3.919,1.173],[5.04,1.485,.96,3.99,1.179],[5.69,1.485,.96,4.01,1.18],
  [6.99,1.485,.96,4.01,1.18],[7.82,1.485,.96,4.01,1.18]
]

const tip=-11.35
function nose(m:Railcar,san:boolean){
  const rows=san?sancheon:original,hood=san?indigo:azure
  const paintStart=san?1.823:1.38,glassStart=san?2.72:4.32
  const glassEnd=san?4.45:5.72
  for(const s of sides){
    const rings=rows.map(([d,w,b,t,l])=>{
      const span=t-l,roof=d>=glassStart?t-(san?2.811:2.793):Math.min(span*.72,Math.max(.28,t-2.7))
      const at=(x:number,y:number):V=>[s*x*w,y,tip+d]
      return [at(0,b),at(.72,b),at(.914,b+(l-b)*.26),at(.989,l),at(1,l+Math.min(.086,span*.18)),
        at(1,t-roof),at(.987,t-roof*.71),at(.933,t-roof*.39),at(.829,t-roof*.169),
        at(.647,t-roof*.052),at(.352,t-roof*.01),at(0,t)]
    })
    const surface=(i:number,k:number,lift=0):V=>{
      const p=rings[i][Math.floor(k)],q=rings[i][Math.ceil(k)],t=k-Math.floor(k)
      return [mix(p[0],q[0],t)+s*lift*.4,mix(p[1],q[1],t)+lift,p[2]-lift*.15]
    }
    // Follow the shaped bonnet and windscreen rather than a flat front plate.
    const bandEdge=(d:number)=>{
      if(d<paintStart)return 11
      if(san)return d<2.32?8:d<2.72?6:5
      if(d<1.91)return 10.32
      if(d<2.62)return 10.17
      if(d<3.48)return 9.73
      if(d<4.08)return 8.65
      return d<=4.32?6.9:5
    }
    const normals=rings.map((ring,i)=>ring.map((p,j):V=>{
      const tangent=(x:V,y:V)=>new Vector3().subVectors(new Vector3(...y),new Vector3(...x))
      const a=tangent(ring[j-1]??p,ring[j+1]??p)
      const b=tangent(rings[i-1]?.[j]??p,rings[i+1]?.[j]??p)
      const v=a.cross(b).normalize().multiplyScalar(s)
      if(j===0||j===11)v.x=0
      return v.toArray()
    }))
    const normal=(i:number,k:number)=>along(normals[i][Math.floor(k)],normals[i][Math.ceil(k)],k-Math.floor(k))
    for(let i=1;i<rings.length;i++){
      const prev=rows[i-1][0],d=rows[i][0]
      const post=prev>=glassEnd
      const e0=bandEdge(prev),e1=bandEdge(d)
      const head=!san&&(post||prev>=glassStart)?0x686e74:hood
      const panel=(finish:Finish,c:number,a:number,b:number,u:number,v:number,lift=0,x=0,y=1)=>{
        const at=(d:number,k:number)=>along(surface(i-1,k,lift),surface(i,k,lift),d)
        const n=(d:number,k:number)=>along(normal(i-1,k),normal(i,k),d)
        const p=at(x,a),q=at(x,b),r=at(y,v),t=at(y,u)
        if(s>0)m.quad(finish,c,p,q,r,t,undefined,[n(x,a),n(x,b),n(y,v),n(y,u)])
        else m.quad(finish,c,q,p,t,r,undefined,[n(x,b),n(x,a),n(y,u),n(y,v)])
      }
      // Split the row wherever the paint boundary crosses a longitudinal
      // seam. This keeps even a wide change in the bonnet stripe continuous.
      const cuts=[0,1]
      for(let j=6;j<11;j++){
        const t=(j-e0)/(e1-e0)
        if(t>0&&t<1)cuts.push(t)
      }
      cuts.sort((a,b)=>a-b)
      for(let j=0;j<11;j++){
        if(j<5){
          const color=j<2?0x60676c:j===2?grey:j===3?(san?0xaeb8bf:azure):white
          panel(paint,color,j,j+1,j,j+1)
          continue
        }
        const edge=(t:number)=>Math.max(j,Math.min(j+1,mix(e0,e1,t)))
        for(let q=1;q<cuts.length;q++){
          const a=cuts[q-1],b=cuts[q],u=edge(a),v=edge(b)
          if(u>j||v>j)panel(paint,white,j,u,j,v,0,a,b)
          if(u<j+1||v<j+1)panel(paint,head,u,j+1,v,j+1,0,a,b)
        }
      }
      if(prev>=glassStart&&d<=glassEnd){
        for(let k=8;k<11;k++){
          const end=k===10&&!san?10.923:k+1
          panel(window,0x19252d,k,end,k,end,.018)
          panel(window,k===8?0x263642:0x354d5a,k===8?8.26:k,end,k===8?8.32:k,end,.023)
        }
      }
      if(prev>=glassStart&&d<=(san?5.69:6.79)){
        const leading=prev===glassStart,last=d===(san?5.69:6.79)
        for(let k=5;k<=6;k++){
          const lo=k===5?5.22:6,hi=k===5?6:6.927
          panel(rubber,0x263038,lo,leading?lo:hi,lo,hi,.023,leading?.39:0)
          if(!leading)panel(window,glass,lo+.036,hi-.069,lo+.036,hi-(last?.14:.069),.035)
        }
        if(!leading){
          m.rod(trim,chassis,surface(i-1,5.268,.029),surface(i-1,7.02,.029),.035,5)
        }
      }
    }
    const first=rings[0]
    const front:V=[0,0,-1]
    for(let j=0;j<11;j++){
      const shade=j<2?0x60676c:j===2?grey:j===3?(san?0xaeb8bf:azure):white
      const a=s>0?j+1:j,b=s>0?j:j+1
      m.quad(paint,shade,first[a],first[b],[0,first[b][1],tip],[0,first[a][1],tip],
        undefined,[normals[0][a],normals[0][b],front,front])
    }
    const wind=rows.findIndex(r=>r[0]===glassStart)
    m.rod(trim,chassis,surface(wind,8,.027),surface(wind,11,.027),.029,5)
    m.rod(trim,tyre,surface(wind,10.17,.041),surface(wind+1,9.056,.042),.017,5)
    // Each lamp is set in a tapered dark recess above the removable nose cap.
    const row=san?2:3
    const point=(k:number,v:number):V=>{
      const a=surface(row,k,.024),b=surface(row+1,k,.024),c=surface(row+2,k,.024)
      return v<.5?along(a,b,v*2):along(b,c,v*2-1)
    }
    const outer=(v:number)=>san?7.24-v*1.32:7.261-v*.62
    const inner=(v:number)=>san?9.11-v*1.49:10.193-v*.97
    const patch=(v:number,u:number)=>point(mix(outer(v),inner(v),u),v)
    for(let a=0;a<6;a++)for(let b=0;b<8;b++){
      const at=(i:number,j:number)=>patch(.067+.838*i/6,.5+(j/8-.5)*(1-(san?.22:.73)*Math.pow((i-3)/3,4)))
      m.quad(window,0x17242b,at(a,b),at(a+1,b),at(a+1,b+1),at(a,b+1))
    }
    for(const t of [.36,.655]){
      const p=patch(san?t:.493,san?.5:t)
      const end:V=[p[0]+s*.012,p[1]+.021,p[2]-.027]
      m.rod(rail,grey,p,end,.092,8)
      m.rod((t>.5)===san?led:light,0xfff3cf,end,[end[0]+s*.008,end[1]+.012,end[2]-.011],.066,8)
    }
    if(!san)for(let q=0;q<5;q++){
      const k=10.417+q*.125
      m.rod(rubber,chassis,point(k,.125),point(k,.668),.015,4)
    }
    if(san)for(let i=0;i<5;i++)for(let j=0;j<3;j++){
      const v=.17+i*.108,k=inner(v)+.22+j*.205
      m.quad(rubber,chassis,point(k,v),point(k+.098,v),point(k+.098,v+.05),point(k,v+.05))
    }
    m.tube(trim,0x58606a,[4,5,6,7,8,9,10,11].map(k=>surface(row,k,.009)),.009,4)
    // Project each access cover onto the tapered flank, including the
    // skirt below the horizontal waist seam.
    const flank=(d:number,y:number):V=>{
      const i=rows.findIndex(r=>r[0]>=d)
      const t=(d-rows[i-1][0])/(rows[i][0]-rows[i-1][0])
      const at=(j:number)=>along(rings[i-1][j],rings[i][j],t)
      let j=1
      while(j<10&&at(j+1)[1]<y)j++
      const a=at(j),b=at(j+1)
      return [mix(a[0],b[0],(y-a[1])/(b[1]-a[1]))+s*.012,y,tip+d]
    }
    const hatch=(d:number,y:number,w:number,h:number)=>{
      m.ring(trim,0x454b52,flank,d,y,w,h,.105,.016,flank,.089,2)
      for(const v of sides)m.sheet(trim,0x404851,flank,d-w*.43,y+v*h*.31,d-w*.28,y+v*h*.31+.03)
    }
    hatch(san?2.36:3.19,san?2.07:1.89,1.08,san?1.11:1.01)
    hatch(san?1.57:1.92,san?.819:1.416,.616,.351)
    hatch(san?3.98:4.53,1.715,.31,.327)
    const marker=sideAt(s*(san?1.49:1.413))
    m.ring(trim,0x9d9d9e,marker,tip+7.29,2.027,.711,1.796,.044,.018)
    m.box(trim,tyre,[s*(san?1.497:1.42),2.055,tip+7.553],[.012,.212,.028])
  }
}

function emblem(m:Railcar,s:number,w:number){
  const at=(u:number,v:number):V=>[s*(w+.023),1.975+v*.428,-5.401-s*(u+.23*v)*.451]
  const bar=(a:number,b:number,c:number,d:number,color=0x182f81)=>{
    const r=.103/Math.hypot(d-b,c-a),x=(b-d)*r,y=(c-a)*r
    m.quad(paint,color,at(a-x,b-y),at(c-x,d-y),at(c+x,d+y),at(a+x,b+y))
  }
  bar(-1.649,0,-1.649,1)
  bar(-1.618,.412,-1.049,1)
  bar(-1.364,.673,-.991,0)
  bar(-1.008,.94,-.051,.94)
  bar(-.535,0,-.535,.99)
  bar(-.025,1,.933,0)
  bar(.013,0,.655,.835,0xc4233f)
  m.quad(paint,0xc4233f,at(.529,.826),at(.742,.853),at(1.52,1.307),at(1.196,1.25))
}

function powerCar(m:Railcar,san:boolean){
  const w=san?1.485:1.405,height=san?4.01:4.06
  nose(m,san)
  const start=tip+7.82,end=11.23
  m.body(start,end,w*2,height,white)
  m.bogie(-5.71)
  m.bogie(8.51)
  m.box(trim,grey,[0,.726,1.423],[w*1.88,.614,10.39])
  m.box(rubber,chassis,[0,2.25,11.263],[2.49,2.52,.162])
  m.pantograph(5.44,1,height)
  for(const s of sides){
    const pane=(d:number)=>sideAt(s*(w+d))
    const side=pane(.009)
    m.sheet(paint,san?0xb1bcc4:azure,side,start,1.156,end,1.244)
    m.sheet(paint,san?indigo:0xcad1d7,side,8.983,1.258,end,3.531)
    m.sheet(alloy,san?0xd6dce1:0x626262,pane(.017),start+.127,1.732,9.315,2.955)
    if(!san){
      for(let i=0;i<10;i++)m.sheet(trim,0x535255,pane(.022),start+.127,1.765+i*.117,9.304,1.792+i*.117)
      m.sheet(paint,azure,pane(.01),start,3.182,end,3.261)
    }
    const vent=(z:number,y:number):V=>[s*(w-.33*(y-height+.46)+.017),y,z]
    for(const [a,b] of [[start+.063,2.617],[7.375,end-.16]]){
      m.sheet(rubber,0x242d36,vent,a,height-.46,b,height-.052)
      for(let z=a+.145;z<b;z+=.286)m.sheet(alloy,grey,vent,z,height-.46,z+.048,height-.052)
    }
    emblem(m,s,w)
  }
}

function trailer(m:Railcar,san:boolean,end:boolean,special:boolean){
  const half=end?10.85:9.35,w=san?1.485:1.405
  const start=-half+.15,stop=half-.15
  m.body(start,stop,w*2,3.72,white,.88)
  m.box(alloy,grey,[0,.711,0],[w*2-.15,.439,2*half-3.3])
  m.box(rubber,chassis,[0,2.237,half-.04],[2.386,2.65,.2])
  m.box(rubber,chassis,[0,2.237,-half+.04],[2.386,2.65,.2])
  m.bogie(end?-half+2.92:-half)
  for(const s of sides){
    const at=(offset:number)=>sideAt(s*(w+offset))
    const door=start+(end?4.746:1.219)
    m.sheet(paint,san?glass:band,at(.005),end?door-.389:start,1.866,stop,2.651)
    m.sheet(paint,san?0xabb8c0:azure,at(.005),start,1.157,stop,1.218)
    if(end){
      // The early set's motorised trailer has a ventilated equipment bay.
      if(san){
        const S=at(.009)
        m.quad(paint,indigo,S(start,1.238),S(start+1.798,1.238),S(start+1.151,3.245),S(start,3.245))
      }else for(let j=0;j<3;j++){
        const z=start+.864+j*1.17
        m.sheet(alloy,0x818991,at(.009),z-.486,1.482,z+.486,2.858)
        for(let n=0;n<6;n++)m.sheet(trim,0x606568,at(.017),z-.47,1.53+n*.236,z+.47,1.578+n*.236)
      }
    }
    const n=end?7:special?9:11,a=door+.641,pitch=(stop-.93-a)/n
    for(let j=0;j<n;j++){
      const z=a+(j+.5)*pitch
      const tint=(j%3===1)?0x626a68:0x465965
      m.round(monitor,tint,at(.014),z,2.251,pitch-.16,.674,.06,2)
      m.sheet(monitor,0x989d90,at(.019),z-pitch*.43,2.473,z+pitch*.43,2.503)
      for(const q of sides){
        const x=z+q*pitch*.238
        m.sheet(window,0x384a54,at(.023),x-.111,1.918,x+.111,j%4===0?2.237:2.121)
      }
    }
    m.sheet(paint,san?indigo:special?0xb63242:0x09808a,at(.019),door-.463,1.126,door+.463,3.258)
    m.ring(trim,0x303b44,at(.025),door,2.192,.93,2.129,.042,.032,at(.025),.023,2)
    m.round(window,glass,at(.026),door,2.263,.306,.58,.06,2)
    m.sheet(rail,white,at(.028),door+.28,1.793,door+.322,2.122)
    m.sheet(monitor,0xde922b,at(.029),door-.181,2.826,door+.181,2.905)
    m.box(rail,grey,[s*(w-.052),1.087,door],[.153,.064,1.026])
    m.box(rubber,chassis,[s*(w-.081),2.205,stop+.085],[.093,2.058,.169])
  }
}
