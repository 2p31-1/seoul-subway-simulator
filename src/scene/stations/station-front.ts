import * as T from 'three'
import {canvasMap} from '../materials.ts'
import {stationKey} from './ansan-line.ts'
import {finishPitch} from '../platform-finish.ts'
import {tint,type Batch,type ProfilePoint} from '../geometry.ts'
import {vergeLand} from '../verge.ts'
import {lineShed} from './line-sheds.ts'
import type {Course,Platform} from '../../course.ts'

// Street fronts of the elevated stations of Lines 3 and 4. Without them a
// station seen from the road is only a long shed on piers. The links to the
// photographs are in docs/seoul-line34-platforms.md. Which part is glass or
// panel, the colours and the shape of the name board come from the pictures.
// All sizes are estimates in metres. Heights are measured from the street.

type Name=Readonly<{style:'letters'|'board'|'slats'|'dome',color:number,text?:number,width:number,
  /** Bottom edge above the street, or above the parapet when missing. */
  y?:number,at?:number}>
type Front=Readonly<{
  /** Side of the track in the direction of rising station codes. */
  sides:readonly (1|-1)[]
  /** Centre along the track in the same direction. */
  at:number
  length:number
  depth:number
  /** Free strip between the platform edge or outer track and the front. */
  gap?:number
  /** Height of the parapet and of the open space below the front. */
  top:number
  foot?:number
  wall:number
  finish?:'wall-panel'|'wall-square'|'wall-brick'
  /** Masonry or painted base course. */
  base?:readonly [height:number,color:number,finish:'wall-brick'|'wall-panel'|'cement']
  /** Window strips: sill, head and glass colour. */
  ribbons?:readonly (readonly [sill:number,head:number,color:number])[]
  /** Painted strips: bottom, height and colour. */
  stripes?:readonly (readonly [y:number,height:number,color:number])[]
  /** Painted fields left and right of the middle. */
  fields?:readonly (readonly [at:number,width:number,y:number,height:number,color:number])[]
  /** Glass in the middle of the front. */
  feature?:Readonly<{kind:'grid'|'keystone'|'drum'|'arch',width:number,y:number,top:number,color:number}>
  /** Single windows: centre, width, sill, height. */
  windows?:readonly (readonly [at:number,width:number,sill:number,height:number])[]
  /** Doorways: centre and width. */
  doors:readonly (readonly [at:number,width:number])[]
  canopy?:Readonly<{color:number,out:number,height:number,piers?:number,/** Depth of the fascia. */tall?:number}>
  lift?:Readonly<{at:number,width:number,top:number,color:number}>
  name?:Name
  /** Lower building with a deep fascia under a tiled hip roof and a lantern. */
  pavilion?:Readonly<{at:number,length:number,fascia:number,tiles:number,lantern:number}>
  /** Glazed gallery on slanted struts. Its foot rises along the front. */
  gallery?:Readonly<{at:number,width:number,out:number,low:number,high:number,top:number,glass:number,strut:number}>
  /** Round posts under an edge beam: spacing, height, colour of the shaft and the foot. */
  posts?:readonly [every:number,height:number,shaft:number,foot:number]
  /** Barrel roof of tinted panes behind the parapet: rise and colour. */
  vault?:Readonly<{rise:number,color:number}>
  /** Blocks that step forward and up: centre, width, top and depth. */
  blocks?:readonly (readonly [at:number,width:number,top:number,out:number])[]
  /** Stairs beside the building under a half round roof of coloured glass:
   * centre along the front, clear width and glass colour. */
  stair?:Readonly<{at:number,width:number,color:number}>
  /** Roofed footbridge over the road, with a flight and a lift on the far
   * pavement: centre along the front, reach, deck height, place of the pier
   * on the near pavement and colour of the frame. `turn` is the way the
   * flight goes down. */
  bridge?:Readonly<{at:number,reach:number,deck:number,pier:number,color:number,turn:1|-1}>
}>

const fronts:Readonly<Record<string,Front>>={
  // Daegok. Red tiled building with dark ribs, a strip of dark windows below
  // the eaves, a pale lift shaft and a blue board on the roof.
  'K3/314':{sides:[-1],at:0,length:72,depth:3.2,top:12.6,wall:0xb9807a,finish:'wall-square',
    ribbons:[[10.2,11.9,0x33454c],[5.3,6.9,0x3e5158]],stripes:[[9.6,.34,0x96655c],[7.5,.3,0x96655c],[4.5,.3,0x96655c]],
    doors:[[-9,6],[2,6]],canopy:{color:0x7a5650,out:1.4,height:3.5},lift:{at:15,width:6,top:7.6,color:0xc9c6ba},
    name:{style:'board',color:0x2f66b4,width:7}},
  // Wondang. White panels with orange bands. The road passes below.
  'K3/316':{sides:[1,-1],at:0,length:90,depth:1.6,top:12.9,foot:5.2,wall:0xdcdfde,
    ribbons:[[10.4,11.9,0x2e3b42],[6.2,7.5,0x2e3b42]],stripes:[[12.1,.6,0xc9694a],[8.3,.42,0xc9694a]],
    doors:[],name:{style:'board',color:0x2f7fa6,width:7}},
  // Surisan. Pale panels and a glazed gallery on slanted green struts (#44225),
  // and a green footbridge over the road (#44233, #44230, #44235).
  'K4/445':{sides:[-1],at:0,length:56,depth:3.4,top:12.8,wall:0xd6d3ca,
    ribbons:[[8.2,11,0x3f5a62]],doors:[[-12,7]],canopy:{color:0xcfccc4,out:1.5,height:3.4},
    feature:{kind:'grid',width:24,y:4.4,top:8.6,color:0x3b5358},gallery:{at:0,width:26,out:2.6,low:6.3,high:8.9,top:11.4,glass:0x4f7078,strut:0x4f9a84},
    bridge:{at:-22,reach:22.6,deck:5.9,pier:12.6,color:0x4f9d6e,turn:-1},
    name:{style:'letters',color:0x3f74c0,width:9,at:20}},
  // Daeyami. An orange concrete edge on round posts above the road and a
  // slatted board (#28697).
  'K4/446':{sides:[-1],at:0,length:0,depth:.6,top:9.4,wall:0xd9d9d2,doors:[],
    stripes:[[5.9,1.35,0xcf8a4a]],posts:[9.6,5.9,0xdcd3bd,0xc98a56],name:{style:'slats',color:0xd9dcd9,text:0x2f55a8,width:9.4,y:8.2}},
  // Banwol. Low brick house below the railway: an entrance pavilion under a
  // brown hip roof, a flat wing and a slatted board on it (#18990, #46570).
  // Place and size follow the footprint on the map.
  'K4/447':{sides:[-1],at:64,length:56,depth:16,gap:14,top:4.1,wall:0x9a6a5c,finish:'wall-brick',
    stripes:[[3.4,.72,0xb7c0cc]],doors:[[-13,6.4],[4,3.4]],canopy:{color:0xb7c0cc,out:2.1,height:3.05},
    windows:[[-4.5,3.6,1,1.5],[12,4.6,1,1.5],[21,4.6,1,1.5]],pavilion:{at:-14,length:25,fascia:0xc2cad4,tiles:0x7d5b4c,lantern:0x9cc4ba},
    ribbons:[],name:{style:'slats',color:0xe4e6e3,text:0x2f55a8,width:8,at:5}},
  // Sangnoksu. Cream panels, one window strip between fine pink lines and
  // large blue letters on the wall itself.
  'K4/448':{sides:[1,-1],at:0,length:84,depth:1.5,top:13,foot:3.6,wall:0xe3ded0,
    ribbons:[[7,8.7,0x2c363d]],stripes:[[8.75,.62,0xcdb3a4],[6.35,.6,0xcdb3a4]],base:[3.6,0x7b5a54,'wall-brick'],
    doors:[[0,10]],name:{style:'letters',color:0x3b62a6,width:15,y:9.7}},
  // Jungang. A long cream wall over red brick.
  'K4/450':{sides:[1,-1],at:0,length:110,depth:1.5,top:12.4,foot:3.8,wall:0xe6dfca,
    ribbons:[[7.6,9.1,0x323d42]],stripes:[[9.15,.55,0x8fb8cc],[7,.55,0x8fb8cc],[5.1,.26,0xdcbca8]],base:[3.8,0x9c7268,'wall-brick'],windows:[[-47,7,1.7,1.5],[-22,8,1.7,1.5],[14,8,1.7,1.5],[27,8,1.7,1.5],[40,8,1.7,1.5],[50,5,1.7,1.5]],
    doors:[[0,9],[-34,5]],name:{style:'letters',color:0x35404f,width:6.4,y:5.5,at:-14}},
  // Gojan. Pale stone panels under a strip of green glass, a black porch,
  // a green glass lift tower and the pale blue vault of the shed (#26208).
  'K4/451':{sides:[1,-1],at:0,length:60,depth:2.4,top:12.2,wall:0xd3cbc6,
    ribbons:[[9,11.6,0x62907f]],base:[.9,0xaaa49c,'cement'],windows:[[-25,6,1.6,2],[-15,6,1.6,2],[25,6,1.6,2]],
    doors:[[0,8]],canopy:{color:0x2b2b30,out:1.6,height:3.1,tall:1.5},vault:{rise:1.7,color:0x9cc6d6},lift:{at:17,width:4.6,top:14.6,color:0x86b8ad},
    name:{style:'letters',color:0x5a9fd0,width:9}},
  // Choji. White panels with blue and lilac fields, tall glass above the
  // porch and blue letters on the roof edge.
  'K4/452':{sides:[1,-1],at:0,length:62,depth:2.4,top:12,wall:0xe2e0d8,
    ribbons:[],windows:[[-20,5,7.6,1.9],[14,6,7.6,1.9],[25,6,7.6,1.9],[20,5,1.4,1.7]],fields:[[-14,9,0,6.4,0x9cc6dc],[-11,4.4,6.4,2.8,0xc9b4cf],[13,4,0,3.4,0xdcc0c8]],
    feature:{kind:'grid',width:11,y:4.6,top:11.2,color:0x4f8c98},
    doors:[[0,7]],canopy:{color:0xd2cfc6,out:3.4,height:3.6,piers:0x8a4a3c},name:{style:'letters',color:0x3d5fa8,width:10}},
  // Singiloncheon. White panels with brown joints, green glass strips and a
  // tapering window that ends in a half circle.
  'K4/454':{sides:[1],at:0,length:46,depth:5,gap:1.2,top:12,wall:0xe3dfda,
    ribbons:[[8,10.4,0x3f8f86],[3.4,5.8,0x274a50]],feature:{kind:'keystone',width:8.6,y:.9,top:13.2,color:0x4aa294},
    doors:[[12,6]],canopy:{color:0x3f9a5e,out:2.2,height:3.6},stair:{at:26.6,width:5,color:0x2f9c76},name:{style:'letters',color:0xe9ecee,width:10,y:14.1}},
  // Jeongwang. A great white arch between dark gridded glass.
  'K4/455':{sides:[1,-1],at:0,length:52,depth:2,top:12,wall:0x4a4d4c,
    ribbons:[],feature:{kind:'arch',width:19,y:0,top:16.4,color:0xe6e5e0},doors:[[0,8]],vault:{rise:2.7,color:0x8d8074},name:{style:'dome',color:0xe8ebe4,width:6.4,y:15.4}},
  // Oido. Stepped white building with a glazed half drum above the porch
  // (#46319). It stands south of the platforms on the map.
  'K4/456':{sides:[-1],at:-92,length:64,depth:10,gap:4,top:11.4,wall:0xe6e6e1,
    ribbons:[[4.6,6.2,0x3f7f78]],blocks:[[-8.6,7,13.4,1.6],[8.6,7,13.4,1.6],[-18.5,11,12.2,2.8],[19.5,12,9.2,2.8]],feature:{kind:'drum',width:9,y:3.9,top:14.6,color:0x4c8f86},
    doors:[[0,9]],canopy:{color:0x8b8d8c,out:3.6,height:3.6},name:{style:'letters',color:0x3b6fc4,width:9,y:15.6}}
}
/** Footprint on the map that the front at Banwol replaces. */
export const frontSite=(line:string,x:number,z:number)=>line==='K4'&&x===-6568&&z===28211
export const stationFrontOf=(c:Course,st:Platform):Front|undefined=>st.stop.code==='K256'?undefined:fronts[stationKey(c.line.code,st.stop.code)]

const css=(c:number)=>'#'+c.toString(16).padStart(6,'0')
const font=(px:number)=>'700 '+px+'px Seoul,"Malgun Gothic",sans-serif'
/** Printed name of the station. Letters on a frame leave the rest open. */
function nameSign(b:Batch,st:Platform,name:Name){
  const key='Seoul station front '+b.course.line.code+st.stop.code
  if(typeof document==='undefined')return key
  if(!b.kit.has(key)){
    const plain=name.style==='letters'
    const map=b.kit.keep(canvasMap(1024,384,(g,w,h)=>{
      g.clearRect(0,0,w,h)
      const dome=name.style==='dome'
      if(dome){
        g.fillStyle='#3f8a70';g.beginPath();g.ellipse(w/2,h*.78,w/2,h*.78,0,Math.PI,0);g.fill()
        g.fillStyle=css(name.color);g.beginPath();g.ellipse(w/2,h*.78,w*.46,h*.7,0,Math.PI,0);g.fill()
        g.fillStyle='#2a2d2a';g.fillRect(0,h*.78,w,h*.22)
      }else if(!plain){
        g.fillStyle=css(name.color);g.fillRect(0,0,w,h)
        if(name.style==='slats'){g.fillStyle='#a9b0b2';for(let y=10;y<h;y+=30)g.fillRect(0,y,w,7)}
      }
      g.textAlign='center';g.textBaseline='middle'
      g.fillStyle=css(plain?name.color:dome?0x2c5a80:name.text??0xf4f6f6)
      const letters=Array.from(st.stop.name+'역'),pitch=Math.min(230,(w-120)/letters.length)
      g.font=font(Math.min(218,pitch*1.02))
      letters.forEach((t,i)=>g.fillText(t,w/2+(i-(letters.length-1)/2)*pitch,dome?h*.46:h*.36))
      if(dome)g.fillStyle='#e8c65a'
      g.font=font(dome?58:72);g.fillText(st.stop.en+' Station',w/2,dome?h*.89:h*.82,w-60)
    }))
    b.kit.set(key,new T.MeshStandardMaterial({map,roughness:.6,alphaTest:plain||name.style==='dome'?.5:0}))
  }
  return key
}
function porchSign(b:Batch,st:Platform){
  const key='Seoul station porch '+b.course.line.code+st.stop.code
  if(typeof document==='undefined')return key
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(768,96,(g,w,h)=>{
    g.fillStyle='#2467b5';g.fillRect(0,0,w,h)
    g.fillStyle='#f4f6f6';g.textBaseline='middle'
    g.beginPath();g.arc(58,h/2,31,0,7);g.fill()
    g.textAlign='center';g.fillStyle='#2467b5';g.font=font(26);g.fillText(st.stop.code,58,h/2+1,56)
    g.fillStyle='#f4f6f6';g.textAlign='left';g.font=font(56);g.fillText(st.stop.name,112,h/2+2,290)
    g.font=font(27);g.fillText(st.stop.en,424,h/2+1,190)
    g.textAlign='right';g.font=font(28);g.fillText('출입구',w-26,h/2+1)
  }))
  b.ownSign(key)
  return key
}

/** Street front beside the outer edges lo and hi of the station. */
export function stationFront(b:Batch,st:Platform,lo:number,hi:number){
  const f=stationFrontOf(b.course,st)
  if(!f)return
  const c=b.course,dir=c.dir,street=(st.ground??0)-c.frame(st.d).y
  for(const wanted of f.sides){
    // Sides and offsets are written for the outbound course.
    const s=wanted*dir*c.layoutSign(st.d),mid=st.d+f.at*dir
    const edge=s<0?lo:hi,inner=edge+s*(f.gap??.12),out=inner+s*f.depth,yaw=s*Math.PI/2
    const y=(h:number)=>street+h,at=(t:number)=>mid+t*dir
    const point=(t:number,h:number,o=0)=>b.coord(at(t),out+s*o,y(h))
    const box=(mat:string,t:number,h:number,o:number,along:number,tall:number,deep:number,color:number)=>
      b.box(mat,at(t),out+s*o,y(h),deep,tall,along,color)
    const strip=(mat:string,t0:number,t1:number,h0:number,h1:number,o:number,color:number,pitch=2)=>{
      const [a,z]=[at(t0),at(t1)].sort((p,q)=>p-q)
      b.sweep(mat,a,z,[[out+s*o,y(h0)],[out+s*o,y(h1)]] as ProfilePoint[],color,pitch,6)
    }
    const half=f.length/2,foot=f.foot??0,finish=f.finish??'wall-panel'
    if(!f.length){
      // Only the edge beam and the board of an open station.
      for(const [h,tall,color] of f.stripes??[])strip('paint',-st.half,st.half,h,h+tall,.05,color)
      const land=vergeLand.get(c)
      if(f.posts)for(let [every,h,shaft,foot]=f.posts,t=-Math.floor(st.half/every)*every;t<st.half;t+=every){
        const p=point(t,0,-.7)
        if(land?.railPierClear&&!land.railPierClear(p.x,p.z,1.6))continue
        b.pole('cement',at(t),out-s*.7,y(h/2-.4),.42,h+.8,shaft)
        b.pole('paint',at(t),out-s*.7,y(.3),.47,1.8,foot)
      }
    }else{
      const [a,z]=[at(-half),at(half)].sort((p,q)=>p-q)
      const low=foot?foot:-1.2
      // The shell: street face, roof and both ends.
      b.sweep(finish,a,z,[[out,y(low)],[out,y(f.top)]],f.wall,finishPitch[finish],6)
      b.sweep('cement',a,z,[[out,y(f.top)],[inner,y(f.top)]],0x9a9b97,2,6)
      if(f.gap){
        b.sweep(finish,a,z,[[inner,y(f.top)],[inner,y(low)]],f.wall,finishPitch[finish],6)
        // The same windows face the platform.
        for(const [sill,head,color] of f.ribbons??[]){
          b.sweep('base',a+.6,z-.6,[[inner-s*.03,y(head)],[inner-s*.03,y(sill)]],color,2,6)
          for(const h of [sill,head,(sill+head)/2])b.sweep('steel',a+.6,z-.6,[[inner-s*.07,y(h+.04)],[inner-s*.07,y(h-.04)]],0x767c7d,1,6)
          for(let q=a+.6;q<z-.5;q+=2.4)b.box('steel',q,inner-s*.05,y((sill+head)/2),.05,head-sill,.08,0x767c7d)
        }
      }
      if(foot)b.sweep('cement',a,z,[[inner,y(foot)],[out,y(foot)]],0x6d6e6b,2,6)
      for(const t of [-half,half])b.box(finish,at(t),(inner+out)/2,y((low+f.top)/2),f.depth,f.top-low,.16,f.wall)
      b.sweep('steel',a,z,[[out+s*.16,y(f.top-.12)],[out+s*.16,y(f.top+.14)],[out-s*.2,y(f.top+.14)]],0x8f9594,1,6)
      // The shell hides the sky behind the platform windows. A lit sheet
      // stands in for the daylight that comes round it.
      const pane=lineShed(c,st)?.wall
      if(pane)b.sweep('dangsan-skylight',a,z,[[edge+s*.09,pane.sill],[edge+s*.09,pane.head]],tint(0xe9f1f4,2.1),1,6)
      if(f.base&&foot){
        // Set back below the overhanging upper floor, with dark bays between.
        const [h,color,mat]=f.base,back=inner+s*.25
        b.sweep(mat,a,z,[[back,y(-1.2)],[back,y(h)]],color,mat==='cement'?2:finishPitch[mat],6)
      }else if(f.base){
        const [h,color,mat]=f.base
        strip(mat,-half,half,-1.2,h,.05,color,mat==='cement'?2:finishPitch[mat])
      }
      for(const [t,w,h,tall,color] of f.fields??[])strip(finish,t-w/2,t+w/2,h,h+tall,.02,color,finishPitch[finish])
      for(const [h,tall,color] of f.stripes??[]){
        strip('paint',-half,half,h,h+tall,.03,color)
        if(tall>.5&&!f.foot)continue
        for(let k=1;k<3&&tall>.5;k++)strip('steel',-half,half,h+tall*k/3-.02,h+tall*k/3+.02,.045,0xb7aca4)
      }
      for(const [sill,head,color] of f.ribbons??[]){
        strip('glass',-half+.6,half-.6,sill,head,.04,color)
        strip('base',-half+.6,half-.6,sill,head,.03,color)
        for(const h of [sill,head])strip('steel',-half+.6,half-.6,h-.045,h+.045,.09,0x767c7d)
        const n=Math.round((f.length-1.2)/2.4)
        for(let i=0;i<=n;i++)box('steel',-half+.6+i*(f.length-1.2)/n,(sill+head)/2,.06,.07,head-sill,.09,0x767c7d)
      }
      for(let t=-half+7.2;t<half-3;t+=7.2)if(!foot)box('steel',t,f.top/2,.03,.07,f.top,.07,0x8d8985)
    }
    const open=foot&&f.base?inner+s*.25-out:0
    for(const [t,w,sill,tall] of f.windows??[]){
      const o=open&&sill<foot?s*open:0
      box('base',t,sill+tall/2,o+.05,w,tall,.05,0x45565b)
      box('glass',t,sill+tall/2,o+.09,w,tall,.03,0x9fb4b6)
      const n=Math.round(w/1.5)
      for(let i=0;i<=n;i++)box('steel',t+(i/n-.5)*w,sill+tall/2,o+.1,.07,tall,.08,0x8b9191)
      for(const h of [sill,sill+tall*.4,sill+tall])box('steel',t,h,o+.1,w,.07,.09,0x8b9191)
    }
    for(const [t,w] of f.doors){
      const o=open?s*open:0
      box('base',t,1.5,o+.06,w,3,.05,0x1f2a2e)
      box('glass',t,1.35,o+.1,w-.2,2.6,.03,0x8fb0b4)
      for(let i=0;i<=4;i++)box('steel',t+(i/4-.5)*w,1.5,o+.12,.08,3,.08,0x9ba2a2)
      box('steel',t,2.66,o+.12,w,.07,.08,0x9ba2a2)
      box('tile',t,.06,o+1.5,w+1.2,.16,2.8,0xb9b2a8)
      const canopy=f.canopy
      if(canopy){
        const tall=canopy.tall??.72
        box('paint',t,canopy.height+tall/2,canopy.out/2,w+1.4,tall,canopy.out,canopy.color)
        b.face(porchSign(b,st),at(t),out+s*(canopy.out+.03),y(canopy.height+tall/2),4.6,.575,yaw)
        if(canopy.piers)for(const k of [-1,1])box('wall-brick',t+k*w/2,canopy.height/2,canopy.out-.5,.75,canopy.height,.75,canopy.piers)
      }else b.face(porchSign(b,st),at(t),out+s*.08,y(foot?foot+.34:3.45),4.6,.575,yaw)
    }
    const g=f.feature
    if(g)feature(b,g,point,box,strip)
    if(f.pavilion)pavilion(b,f.pavilion,f.top,f.depth,point,box)
    if(f.gallery)gallery(b,f.gallery,point,box)
    if(f.bridge)footbridge(b,f.bridge,point,box)
    if(f.vault)barrel(b,f.vault,half,f.top,f.depth,point,strip)
    for(const [t,w,top,o] of f.blocks??[]){
      box(finish,t,top/2-.6,o/2,w,top+1.2,o,f.wall)
      box('steel',t,top+.04,o/2,w+.16,.14,o+.16,0x9da2a1)
      // Small green windows on two floors.
      for(const h of [5.3,top-2])for(const k of [-.25,.25])box('base',t+k*w,h,o+.03,w*.3,1.3,.06,0x3f7f78)
    }
    if(f.lift){
      const {at:t,width:w,top,color}=f.lift,glass=color!==0xc9c6ba
      for(const [dt,o,along,deep] of [[0,w*.8,w,.06],[-w/2,w*.4,.06,w*.8],[w/2,w*.4,.06,w*.8]]){
        box(glass?'glass':'wall-panel',t+dt,top/2,o,along,top,deep,color)
      }
      // The car and its guides stay visible through the glass.
      if(glass){
        box('steel',t,top/2,w*.4,w*.16,top,w*.16,0x59625f)
        box('paint',t,top*.62,w*.42,w*.62,2.5,w*.5,0x8f9a98)
      }
      box('base',t,top+.08,w*.4,w+.2,.2,w*.8+.3,0xb9bcb9)
      if(glass){
        for(const k of [-1,0,1])box('steel',t+k*w/2,top/2,w*.8+.04,.12,top,.12,0xb5b9b8)
        for(let h=1.9;h<top;h+=1.9)box('steel',t,h,w*.8+.04,w,.09,.1,0xb5b9b8)
      }
    }
    if(f.stair)stairPorch(b,f.stair,f.depth,f.wall,point,box,(t,h,o)=>b.face(porchSign(b,st),at(t),out+s*o,y(h),4.6,.575,yaw))
    if(f.name){
      const n=f.name,w=n.width,h=w*.375,t=n.at??0,base=n.y??f.top+.35,key=nameSign(b,st,n)
      const o=n.style==='dome'?1.2:n.y!==undefined&&n.y<f.top&&f.length?.12:n.y&&f.length?.6:-.2
      b.face(key,at(t),out+s*(o+.06),y(base+h/2),w,h,yaw)
      if(n.style==='board'||n.style==='slats')box('steel',t,base+h/2,o-.06,w+.16,h+.16,.16,0x9ba1a1)
      if(!f.length||base>f.top){
        for(const k of [-.42,0,.42])b.rod('steel',point(t+k*w,Math.min(f.top,base)-.1,o-.1),point(t+k*w,base+h*.9,o-.1),.045,0x8a9294)
        for(const k of [.12,.62])if(n.style==='letters')box('steel',t,base+h*k,o-.08,w*.94,.05,.05,0x8a9294)
      }
    }
  }
}
type Box=(mat:string,t:number,h:number,o:number,along:number,tall:number,deep:number,color:number)=>void
type Strip=(mat:string,t0:number,t1:number,h0:number,h1:number,o:number,color:number,pitch?:number)=>void
function feature(b:Batch,g:NonNullable<Front['feature']>,point:(t:number,h:number,o?:number)=>T.Vector3,box:Box,strip:Strip){
  const {width:w,y:low,top,color}=g,frame=0x5d6766
  if(g.kind==='grid'){
    strip('base',-w/2,w/2,low,top,.1,color);strip('glass',-w/2,w/2,low,top,.14,0xa9c6ca)
    const n=Math.round(w/1.35),m=Math.round((top-low)/1.3)
    for(let i=0;i<=n;i++)box('steel',(i/n-.5)*w,(low+top)/2,.16,.08,top-low,.1,frame)
    for(let i=0;i<=m;i++)box('steel',0,low+(top-low)*i/m,.16,w,.08,.1,frame)
  }else if(g.kind==='keystone'){
    // Narrow at the foot, a half circle at the head.
    const r=w/2,spring=top-r,n=10,reach=(h:number)=>h<spring?r*(.56+.44*(h-low)/(spring-low)):Math.sqrt(Math.max(0,r*r-(h-spring)**2))
    const hs=[low,low+(spring-low)*.34,low+(spring-low)*.67,spring,...Array.from({length:n/2},(_,i)=>spring+r*Math.sin((i+1)*Math.PI/n))]
    for(let i=1;i<hs.length;i++){
      const [p,q]=[hs[i-1],hs[i]],u=reach(p),v=reach(q)
      b.quad('base',point(-u,p,.12),point(u,p,.12),point(v,q,.12),point(-v,q,.12),color)
      for(const k of [-1,1])b.rod('paint',point(k*u,p,.2),point(k*v,q,.2),.16,0xd9d6d0)
      if(i<5)box('steel',0,p,.17,u*2,.09,.1,frame)
    }
    for(const k of [-.5,0,.5])b.rod('steel',point(k*r*.9,low,.17),point(k*r*(k?1.1:1),spring+(k?r*.7:r*.95),.17),.045,frame)
    // White wall behind the round head, above the parapet.
    for(let i=4;i<hs.length;i++){
      const u=reach(hs[i-1])+.8,v=reach(hs[i])+.8*(i===hs.length-1?0:1)
      b.quad('paint',point(-u,hs[i-1],.06),point(u,hs[i-1],.06),point(v,hs[i]+.3,.06),point(-v,hs[i]+.3,.06),0xdedad4)
    }
  }else if(g.kind==='drum'){
    const r=w/2,n=9,p=(i:number,h:number,k=1)=>point(-Math.cos(i*Math.PI/n)*r*k,h,Math.sin(i*Math.PI/n)*r*k*.86)
    for(let i=0;i<n;i++){
      b.quad('base',p(i,low),p(i+1,low),p(i+1,top-1.7),p(i,top-1.7),color)
      b.quad('paint',p(i,top-1.7,1.05),p(i+1,top-1.7,1.05),p(i+1,top,1.05),p(i,top,1.05),0xe6e6e1)
      b.quad('cement',p(i,top,1.05),p(i+1,top,1.05),point(0,top,0),point(0,top,0),0xa9aaa6)
      if(i)b.rod('steel',p(i,low,1.01),p(i,top-1.7,1.01),.05,frame)
      for(const h of [low+2.2,low+4.4,low+6.6])if(h<top-2)b.rod('steel',p(i,h,1.01),p(i+1,h,1.01),.045,frame)
    }
  }else{
    // Ring of white panels in front of a pale recess.
    const r=w/2,inner=r*.7,spring=top-r,n=14,deep=2.4
    const ring=(k:number,q:number,o:number)=>point(-Math.cos(k*Math.PI/n)*q,spring+Math.sin(k*Math.PI/n)*q,o)
    for(let i=0;i<n;i++){
      b.quad('wall-panel',ring(i,inner,deep),ring(i+1,inner,deep),ring(i+1,r,deep),ring(i,r,deep),color,1.2)
      b.quad('paint',ring(i,r,deep),ring(i+1,r,deep),ring(i+1,r,-1),ring(i,r,-1),0xd2d2cc)
      b.quad('paint',ring(i,inner,0),ring(i+1,inner,0),ring(i+1,inner,deep),ring(i,inner,deep),0xc6c6c0)
      // Recessed wall inside the arch.
      const a=ring(i,inner,.3),z=ring(i+1,inner,.3)
      b.quad('wall-square',a,z,point(-Math.cos((i+1)*Math.PI/n)*inner,3.2,.3),point(-Math.cos(i*Math.PI/n)*inner,3.2,.3),0xd9dad4,.8)
      b.rod('steel',ring(i,inner,deep+.02),ring(i,r,deep+.02),.03,0x8f9490)
    }
    for(const k of [-1,1]){
      const t=k*(r+inner)/2
      box('wall-panel',t,(3.4+spring)/2,deep/2,r-inner,spring-3.4,deep,color)
      box('base',t,2.95,deep/2,(r-inner)*.86,.9,deep*.9,0x262b2c)
      for(const q of [-1,1])box('granite',t+q*(r-inner)*.36,1.25,deep-.5,.5,2.5,.5,0xb9b7b0)
    }
    // Glass walls on both sides behind a square grid.
    for(const k of [-1,1]){
      const from=k*r,to=k*(r+15.5),[p,q]=[Math.min(from,to),Math.max(from,to)]
      strip('glass',p,q,2,11.6,.05,0x5b6768)
      for(let h=2;h<=11.7;h+=1.6)strip('steel',p,q,h-.05,h+.05,.1,0xa9acab)
      for(let t=p;t<=q;t+=1.55)box('steel',t,6.8,.08,.08,9.6,.09,0xa9acab)
    }
  }
}
type Point=(t:number,h:number,o?:number)=>T.Vector3
/** A deep pale fascia round the entrance, the hip roof and its lantern. */
function pavilion(b:Batch,g:NonNullable<Front['pavilion']>,top:number,depth:number,point:Point,box:Box){
  const {at:t,length:l,fascia,tiles}=g,over=1.5,front=over,back=-depth-.4,h=top+.12
  box('paint',t,h-.42,(front+back)/2,l+2*over,.84,front-back,fascia)
  // Four slopes up to a flat ridge.
  const rise=2.1,run=5,ring=(k:number,y:number)=>[[-1,front-k],[1,front-k],[1,back+k],[-1,back+k]]
    .map(([e,o])=>point(t+e*(l/2+over-.15-k),y,o))
  const low=ring(.15,h),high=ring(run,h+rise)
  for(let i=0;i<4;i++){
    const j=(i+1)%4
    b.quad('roof-deck',low[i],low[j],high[j],high[i],tiles,1)
    b.rod('base',low[i],high[i],.09,0x6b4b3e)
  }
  b.quad('cement',high[0],high[1],high[2],high[3],0x8b8f8a)
  box('paint',t,h+rise+.35,(front+back)/2,l-2*run-1,.9,front-back-2*run-.6,g.lantern)
  box('steel',t,h+rise+.84,(front+back)/2,l-2*run-.6,.08,front-back-2*run-.2,0xb9cfc9)
  // Pale piers splay out under the eaves on both sides of the doors.
  for(const k of [-1,1])b.rod('paint',point(t+k*5.4,-.2,.95),point(t+k*4.7,h-.8,.5),.62,0xc9cfca,.5)
}
function gallery(b:Batch,g:NonNullable<Front['gallery']>,point:Point,box:Box){
  const {at,width:w,out,low,high,top,strut}=g,n=Math.round(w/1.6),half=w/2
  const foot=(t:number)=>low+(high-low)*(t/w+.5)
  const p=(t:number,h:number,o:number)=>point(at+t,h,o)
  // Glass in front and at both ends, over a pale sloping edge.
  b.quad('base',p(-half,foot(-half),out),p(half,foot(half),out),p(half,top,out),p(-half,top,out),g.glass)
  b.quad('glass',p(-half,foot(-half),out+.04),p(half,foot(half),out+.04),p(half,top,out+.04),p(-half,top,out+.04),0xa9c6ca)
  for(const e of [-half,half])b.quad('base',p(e,foot(e),0),p(e,foot(e),out),p(e,top,out),p(e,top,0),g.glass)
  b.quad('cement',p(-half,foot(-half)-.3,out),p(half,foot(half)-.3,out),p(half,foot(half)-.3,0),p(-half,foot(-half)-.3,0),0xb9b6ac)
  b.rod('paint',p(-half-.1,foot(-half)-.12,out),p(half+.1,foot(half)-.12,out),.36,0xd9d6cc,.7)
  box('paint',at,top+.2,out/2-.1,w+1,.44,out+.9,0xc3bdac)
  for(let i=0;i<=n;i++){
    const t=(i/n-.5)*w
    box('steel',at+t,(foot(t)+top)/2,out+.06,.07,top-foot(t),.09,0x5d6766)
  }
  for(const k of [.36,.7]){
    const h=(t:number)=>foot(t)+(top-foot(t))*k
    b.rod('steel',p(-half,h(-half),out+.06),p(half,h(half),out+.06),.06,0x5d6766)
  }
  // Pairs of struts lean out from the foot of the glass below.
  for(const c of [-.38,-.08,.22,.44])for(const k of [-1,1]){
    const t=c*w+k*1.3
    b.rod('paint',p(c*w+k*.25,4.5,.25),p(t,foot(t)-.35,out-.35),.24,strut)
  }
}
function barrel(b:Batch,g:NonNullable<Front['vault']>,half:number,top:number,deep:number,point:Point,strip:Strip){
  const n=6,arc=(i:number,o=0)=>[top+.15+Math.sin(i*Math.PI/2/n)*(g.rise+o),-(1-Math.cos(i*Math.PI/2/n))*deep+o] as const
  const bays=Math.round(half*2/3.1)
  for(let i=0;i<n;i++){
    const [h,o]=arc(i),[k,q]=arc(i+1)
    b.quad('base',point(-half,h,o),point(half,h,o),point(half,k,q),point(-half,k,q),g.color)
    const [u,v]=arc(i+1,.05)
    b.rod('steel',point(-half,u,v),point(half,u,v),.05,0xb3aca2)
    for(let j=0;j<=bays;j++){
      const t=-half+j*half*2/bays,[a,c]=arc(i,.05)
      b.rod('steel',point(t,a,c),point(t,u,v),.07,0xb3aca2)
    }
  }
  strip('paint',-half,half,top-.35,top+.2,.1,0xd9d8d2)
}
/** Broad steps between two walls. The round glass roof runs over them. */
function stairPorch(b:Batch,g:NonNullable<Front['stair']>,depth:number,wall:number,
  point:(t:number,h:number,o?:number)=>T.Vector3,box:Box,sign:(t:number,h:number,o:number)=>void){
  const {at,width:w,color}=g,head=4.5,r=w/2,n=10,steps=8,frame=0x3d5f58
  for(const k of [-1,1]){
    box('wall-panel',at+k*(r+.4),head/2-.3,-depth/2,.8,head+.6,depth,wall)
    box('steel',at+k*(r-.12),2.5,-depth*.5,.06,.06,depth*.9,0xb5b9b8)
  }
  for(let i=0;i<steps;i++)box('granite',at,(i+1)*.16-.3,-(i+.5)*depth/steps,w,(i+1)*.32+.6,depth/steps,0xa9a59c)
  box('base',at,3.6,-depth+.06,w,head-2,.06,0x5d6b6c)
  box('paint',at,head-.1,.14,w+.2,.62,.18,0x2467b5);sign(at,head-.1,.25)
  const ring=(i:number,o:number)=>point(at-Math.cos(i*Math.PI/n)*r,head+.2+Math.sin(i*Math.PI/n)*r,o)
  const bays=Math.max(2,Math.round(depth/1.25))
  for(let i=0;i<n;i++){
    b.quad('dangsan-skylight',ring(i,.2),ring(i+1,.2),ring(i+1,-depth),ring(i,-depth),color)
    for(let j=0;j<=bays;j++)b.rod('steel',ring(i,.2-(depth+.2)*j/bays),ring(i+1,.2-(depth+.2)*j/bays),.05,frame)
    b.quad('glass',ring(i,.16),ring(i+1,.16),point(at,head+.2,.16),point(at,head+.2,.16),color)
  }
  for(const i of [2.5,5,7.5])b.rod('steel',point(at,head+.2,.2),ring(i,.2),.04,frame)
}
/** Deck on a green girder, posts with open glazing and a flat roof. */
function footbridge(b:Batch,g:NonNullable<Front['bridge']>,point:Point,box:Box){
  const {at:t,reach:r,deck:y,pier,color,turn}=g,w=3,half=w/2,head=y+2.75,glass=0x8fa9ab,rail=0x6d7675,roof=0xb3b5b0
  // The deck ends in a landing, where the flight and the lift stand.
  const end=r+w,n=Math.round(end/2.3)
  box('paint',t,y-.42,end/2,w,.84,end,color)
  box('cement',t,y+.02,end/2,w-.1,.06,end,0xa9a8a2)
  box('paint',t,head+.1,end/2+.2,w+1.1,.2,end+.5,roof)
  box('base',t,head-.03,end/2+.1,w+.7,.06,end+.2,0x8d908c)
  for(const k of [-1,1]){
    const open=(o:number)=>k===turn&&o>r
    for(let i=0;i<=n;i++)box('paint',t+k*half,(y+head)/2,end*i/n-(i===n?.07:0),.14,head-y,.14,color)
    const to=k===turn?r:end
    box('glass',t+k*half,y+1.95,to/2,.03,1.5,to,glass)
    for(const h of [.3,.62,.94,1.16])box('steel',t+k*half,y+h,to/2,.05,.05,to,rail)
    if(open(end))box('paint',t+k*half,head-.12,r+half,.14,.24,w,color)
  }
  box('glass',t,y+1.95,end,w,1.5,.03,glass)
  for(const h of [.3,.62,.94,1.16])box('steel',t,y+h,end,w,.05,.05,rail)
  // Round piers with a cross head on both pavements.
  for(const o of [pier,r+.55]){
    b.rod('paint',point(t,-.8,o),point(t,y-1.2,o),.36,color)
    box('paint',t,y-1.02,o,w-.2,.4,.8,color)
  }
  // The flight goes down along the far pavement.
  const run=y*1.75,a=t+turn*half,o=r+half+.1,wide=2,steps=Math.round(y/.17)
  for(let i=0;i<steps;i++)box('cement',a+turn*run*(i+.5)/steps,y*(1-(i+1)/steps)+.05,o,run/steps+.04,.16,wide,0xaaa79f)
  for(const k of [-1,1]){
    const side=(q:number,h:number)=>point(a+turn*run*q,y*(1-q)+h,o+k*(wide/2+.06))
    b.quad('paint',side(0,-.36),side(1,-.1),side(1,.26),side(0,.26),color)
    for(const h of [.62,1.1])b.rod('steel',side(0,h),side(1,h),.05,rail)
    for(let i=0;i<=5;i++)b.rod('paint',side(i/5,.1),side(i/5,2.5),.1,color)
    b.quad('glass',side(0,1.15),side(1,1.15),side(1,2.45),side(0,2.45),glass)
  }
  const lid=(q:number,k:number,h:number)=>point(a+turn*run*q,y*(1-q)+h,o+k*(wide/2+.45))
  for(const h of [2.52,2.68])b.quad('paint',lid(-.02,-1,h),lid(1.04,-1,h),lid(1.04,1,h),lid(-.02,1,h),h>2.6?roof:0x8d908c)
  for(const k of [-1,1])b.quad('paint',lid(-.02,k,2.52),lid(1.04,k,2.52),lid(1.04,k,2.68),lid(-.02,k,2.68),roof)
  // Glazed lift with a pale head behind the landing.
  const lift=t-turn*(half+1.25),top=head+1.4,q=r+half
  box('glass',lift,top/2,q,2.3,top,2.3,0xa9c0c0)
  box('steel',lift,top/2,q-.6,.2,top,.2,0x59625f)
  box('paint',lift,1.35,q,1.7,2.4,1.7,0x8f9a98)
  for(const u of [-1,1])for(const v of [-1,1])box('steel',lift+u*1.15,top/2,q+v*1.15,.14,top,.14,0x9aa09d)
  for(let h=2.4;h<top-1;h+=2.4)box('steel',lift,h,q,2.36,.1,2.36,0x9aa09d)
  box('wall-panel',lift,top-.3,q,2.5,1.7,2.5,0xc3b8a4)
}
