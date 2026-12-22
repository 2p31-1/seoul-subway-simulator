import * as T from 'three'
import {HALF,random,type Batch} from './geometry.ts'
import {canvasMap,type Surfaces} from './materials.ts'
import {stationFont} from './koreanSigns.ts'
import rows from '../seoul/platform-finish.json' with {type:'json'}

// Masonry shared by the underground platforms. Joints are printed at a
// physical pitch, so a survey colour is the colour of the stone itself.
// Sizes are read off platform photographs against the 2.1 m door leaves.
export type Wall='square'|'brick'|'upright'|'panel'
export type Posts='all'|'stairs'|'none'
type Row={route:string,ids:string[],wall?:Wall,posts?:Posts,clad?:'tile'|'panel'|'steel',radius?:number,guide?:boolean,doors?:'studs'|'pads',seats?:string[],seatsBack?:string[],ledge?:string,stools?:boolean}
export type Finish=Readonly<{wall:Wall,posts:Posts,clad:'tile'|'panel'|'steel',radius:number,round?:boolean,guide:boolean,
  /** Marking at the doors: red studs in the strip, or yellow pads without a strip. */
  doors?:'studs'|'pads',wood:boolean,cabinet:boolean,
  /** Colours of moulded single seats on the wall ledge, in order. */
  seats?:readonly string[],
  /** The platform of trains towards the first stop, where it differs. */
  seatsBack?:readonly string[],ledge?:string,
  /** Separate stools of folded steel sheet instead of a bench. */
  stools?:boolean}>

const known=new Map<string,Omit<Row,'route'|'ids'>>()
for(const {route,ids,...row} of rows as Row[])for(const id of ids){
  // Branch and express services share the stations of their line.
  const key=route.slice(0,2)+'/'+id
  known.set(key,{...known.get(key),...row})
}

/** Lines 5 to 8 opened between 1995 and 2001 with one kit of parts. The
 * later extensions to Hanam, Bucheon and Byeollae use large panels. */
export function secondPhase(route:string,id:string){
  const n=Number(id.replace('P',''))
  return /^K5/.test(route)&&(n<=553||id.startsWith('P'))||route==='K6'&&n<=647||
    route==='K7'&&n>=709&&n<=750||route==='K8'&&n>=810&&n<=827
}
/** Gyeongui–Jungang, Suin–Bundang and Gyeongchun surface platforms share
 * folded roof decks, timber slab benches and red studs at the doors. */
export const railwayOpen=(route:string)=>/^K[cdf]/.test(route)
/** Backless timber slab on two steel blocks, with a pair of low arm rests. */
export function slabBench(b:Batch,d:number,x:number,f:number,wood=0xa8703f){
  b.box('paint',d,x,f+.415,.46,.07,1.8,wood)
  for(const o of [-1,1]){
    b.box('steel',d+o*.58,x,f+.19,.34,.38,.1,0xa3a7a8)
    for(const q of [-.13,.13])b.box('steel',d+o*.3,x+q,f+.49,.024,.09,.024,0xb9bdbe)
    b.box('steel',d+o*.3,x,f+.54,.284,.024,.03,0xb9bdbe)
  }
  b.face('shadow',d,x,f+.03,1.3,3,0,0xffffff,-HALF)
}

/** Jonggak: only the platform towards Cheongnyangni has large panels (#53,
 * #62, 2024); the other one kept its bricks (#33742). */
export const refaced=(route:string,id:string,dir:number)=>route.startsWith('K1')&&id==='131'&&dir<0
/** Undefined for the Tokyo lines, which keep their own finishes. */
export function platformFinish(route:string,id:string,side:number,dir=1):Finish|undefined{
  if(!route.startsWith('K'))return
  const second=secondPhase(route,id),metro=/^K[1-4]/.test(route)
  return {
    wall:route.startsWith('K2')?'brick':second||metro||route==='Ka'?'square':'panel',
    // Side platforms only widen around columns where the stairs come down.
    posts:side<0?'stairs':'all',
    clad:second||/^K[34]/.test(route)?'tile':'panel',
    radius:second?.53:metro?.48:.44,
    round:second||route==='K3'||undefined,
    guide:!second&&!metro&&!/^K[iln]$/.test(route),doors:second?'studs':/^K[ilmn]$/.test(route)?'pads':undefined,wood:second,cabinet:second||metro,
    ...known.get(route.slice(0,2)+'/'+id),
    ...(refaced(route,id,dir)?{wall:'panel' as const}:undefined)
  }
}

const tone=['#eeeeec','#e6e6e4','#ebebe9','#e3e3e1']
/** Materials drawn by finishMaterials(). */
export const finishKeys:readonly string[]=['paving','paving-open','wall-square','wall-brick','wall-upright','wall-panel','ceiling-panel','post-tile','post-tile-flat','locker','door-studs','roof-deck','wave-tile','cable-tray','front-panel','caution-plate','phone-plate']
// Line 1 surface platforms whose stone keeps its polish under a wide roof:
// Deokgye (#24516), Yangju (#30097), Nogyang (#20624), Ganeung (#20501),
// Uijeongbu (#19352), Seokgye (#268), Yongsan (#19178), Yeokgok (#503),
// Bucheon (#27779), Jemulpo (#2041), Byeongjeom (#800) and
// Tangjeong (#5849).
const polished=new Set(['102','106','107','108','109','110','120','135','146','148','158','P157','P173'])
export const openPaving=(line:string,code:string)=>line.startsWith('K1')&&polished.has(code)?'paving':'paving-open'
/** Surfaces calls this on the first request. Tokyo never draws them. */
export function finishMaterials(kit:Surfaces){
  // Trapezoidal ribs of a steel roof deck, 0.2 m apart. V runs along the track.
  const deck=kit.keep(canvasMap(64,256,(c,w)=>{
    for(let i=0;i<4;i++)for(const [y,height,color] of [[0,26,'#f3f3f1'],[26,9,'#a9aaa9'],[35,20,'#cfd0ce'],[55,9,'#dfe0de']] as const){
      c.fillStyle=color;c.fillRect(0,i*64+y,w,height)
    }
  }))
  deck.wrapS=deck.wrapT=T.RepeatWrapping
  kit.set('roof-deck',new T.MeshStandardMaterial({map:deck,roughness:.6,metalness:.1}))
  // 16 stones on 512 px. Polished granite and terrazzo keep a fine speckle.
  const paving=kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#8f8d89';c.fillRect(0,0,w,h)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=tone[(i*3+j*2+(i*j)%3)%4];c.fillRect(i*128+1,j*128+1,126,126)
    }
    const rng=random(619)
    for(let n=0;n<5200;n++){
      c.fillStyle=['#5552','#fff4','#7a6f6528'][n%3]
      c.fillRect(rng()*w,rng()*h,1.5+rng()*1.5,1.5+rng()*1.5)
    }
  }))
  // Four embossed cement tiles of 0.4 m. Raised lines nest around the middle
  // of one edge, and the tiles are laid turned (#543, Gasan Digital Complex).
  const wave=kit.keep(canvasMap(256,256,(c,w,h)=>{
    c.fillStyle='#77796f';c.fillRect(0,0,w,h)
    for(let i=0;i<4;i++){
      c.save();c.translate(64+i%2*128,64+(i>>1)*128);c.rotate([0,1,3,2][i]*Math.PI/2)
      c.fillStyle=tone[i];c.fillRect(-62,-62,124,124)
      c.lineWidth=5
      for(let r=20;r<62;r+=13)for(const [o,color] of [[1.6,'#8f928c'],[-1,'#fbfbf9']] as const){
        c.strokeStyle=color;c.beginPath()
        for(let k=0;k<=4;k++){
          const t=Math.PI*(k+.5)/5-Math.PI/10*(k<1?1:k>3?-1:0),x=-Math.cos(t)*r,y=-62+Math.sin(t)*r*1.25
          if(k)c.lineTo(x,y+o);else c.moveTo(x,y+o)
        }
        c.stroke()
      }
      c.restore()
    }
  }))
  wave.wrapS=wave.wrapT=T.RepeatWrapping
  kit.set('wave-tile',new T.MeshStandardMaterial({map:wave,roughness:.78}))
  // Three rows of slots along the pressed tray, 0.13 m apart
  // (Songnae #4332, Yeokgok #4337, Dongam #4321).
  const tray=kit.keep(canvasMap(64,64,(c,w,h)=>{
    c.fillStyle='#f4f3ef';c.fillRect(0,0,w,h)
    c.fillStyle='#4a453d'
    for(let i=0;i<3;i++)for(let j=0;j<2;j++)c.fillRect(((i*18+37)%64),j*32+8,8,17)
  }))
  tray.wrapS=tray.wrapT=T.RepeatWrapping
  kit.set('cable-tray',new T.MeshStandardMaterial({map:tray,roughness:.7}))
  // Plates on the railings of the express roads (Jung-dong #4334).
  kit.set('caution-plate',new T.MeshStandardMaterial({map:kit.keep(canvasMap(384,288,(c,w,h)=>{
    c.fillStyle='#e8b91f';c.fillRect(0,0,w,h)
    c.strokeStyle='#23211c';c.lineWidth=9;c.lineJoin='round'
    c.beginPath();c.moveTo(52,58);c.lineTo(88,118);c.lineTo(16,118);c.closePath();c.stroke()
    c.fillStyle='#23211c';c.fillRect(48,78,8,22);c.fillRect(48,104,8,7)
    c.textAlign='center';c.textBaseline='middle'
    c.fillStyle='#a8291d';c.font=`800 52px ${stationFont}`;c.fillText('열차접촉주의',238,92,276)
    c.fillStyle='#23211c';c.font=`600 25px ${stationFont}`
    c.fillText('급행열차가 통과합니다',w/2,170,350);c.fillText('난간에 기대지 마세요',w/2,212,350)
  })),roughness:.6}))
  // Red plates over the emergency telephones (Nokcheon #29600, Sosa #274).
  kit.set('phone-plate',new T.MeshStandardMaterial({map:kit.keep(canvasMap(192,192,(c,w,h)=>{
    c.fillStyle='#cf2c3c';c.fillRect(0,0,w,h)
    c.strokeStyle='#ffffff';c.lineCap='round';c.lineWidth=17
    c.beginPath();c.arc(118,46,58,Math.PI*.58,Math.PI*1.02);c.stroke()
    c.lineWidth=27
    for(const [x,y,u,v] of [[58,36,68,52],[96,94,112,102]]){c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.stroke()}
    c.fillStyle='#ffffff';c.textAlign='center';c.textBaseline='middle'
    c.font=`800 46px ${stationFont}`;c.fillText('SOS',w/2,156,150)
  })),roughness:.55}))
  // Stone and metal panels of the station buildings, 1.2 × 0.8 m
  // (Dongam #24546, Baegun #25133, Singil #24478, Hoegi #25645).
  const front=kit.keep(canvasMap(256,256,(c,w,h)=>{
    c.fillStyle='#8b8a86';c.fillRect(0,0,w,h)
    for(let i=0;i<3;i++)for(let j=0;j<2;j++){
      c.fillStyle=['#f5f5f3','#eeeeec','#f1f1ef','#ebebe9'][(i*3+j)%4]
      c.fillRect(Math.round(i*w/3)+1,j*h/2+1,Math.round(w/3)-2,h/2-2)
    }
  }))
  front.wrapS=front.wrapT=T.RepeatWrapping
  kit.set('front-panel',new T.MeshStandardMaterial({map:front,roughness:.74}))
  // U runs up the wall and V along the track.
  const tiles=(name:string,rows:number,columns:number,joint:number,color:string,bond=false,roughness=.31)=>{
    const map=kit.keep(canvasMap(256,256,(c,w,h)=>{
      c.fillStyle=color;c.fillRect(0,0,w,h)
      const u=w/rows,v=h/columns
      for(let i=0;i<rows;i++){
        const shift=bond&&i%2?v/2:0
        for(let j=-1;j<columns;j++){
          c.fillStyle=tone[(i*3+(j+columns)%columns*2)%4]
          c.fillRect(i*u+joint/2,j*v+shift+joint/2,u-joint,v-joint)
        }
      }
    }))
    map.wrapS=map.wrapT=T.RepeatWrapping
    kit.set(name,new T.MeshStandardMaterial({map,roughness,metalness:.02}))
    return map
  }
  paving.wrapS=paving.wrapT=T.RepeatWrapping
  kit.set('paving',new T.MeshStandardMaterial({map:paving,roughness:.33}))
  // Open platforms are walked on in the rain. The same stone has lost its polish.
  kit.set('paving-open',new T.MeshStandardMaterial({map:paving,color:0xd2d2d0,roughness:.74}))
  tiles('wall-square',4,4,2.6,'#55534e')
  tiles('wall-brick',4,2,3,'#5c5a55',true)
  tiles('wall-upright',2,4,2.6,'#55534e')
  tiles('wall-panel',2,1,1.6,'#6c6b69')
  tiles('ceiling-panel',2,1,1.4,'#8c8a86',false,.82)
  // A unit cylinder carries U around and V up. 0.1 × 0.2 m tiles on a
  // post about 1.06 m across and 2.9 m high.
  const post=tiles('post-tile',4,4,5,'#4d4b47')
  post.repeat.set(8.25,3.5)
  const face=kit.keep(post.clone())
  face.repeat.set(2,3.5)
  kit.set('post-tile-flat',new T.MeshStandardMaterial({map:face,roughness:.31,metalness:.02}))
  // Uncoloured warning studs, tinted where they are laid.
  const studs=kit.keep(canvasMap(256,256,(c,w,h)=>{
    c.fillStyle='#d2d0ce';c.fillRect(0,0,w,h)
    c.strokeStyle='#8f8b89';c.lineWidth=3;c.strokeRect(0,0,w,h)
    for(let i=0;i<6;i++)for(let j=0;j<6;j++){
      c.beginPath();c.arc(w/6*(i+.5),h/6*(j+.5),11,0,Math.PI*2)
      c.shadowColor='#4a3a3a';c.shadowBlur=3;c.shadowOffsetY=4
      c.fillStyle='#f4f2f0';c.fill()
    }
  }))
  studs.wrapS=studs.wrapT=T.RepeatWrapping
  kit.set('door-studs',new T.MeshStandardMaterial({map:studs,bumpMap:studs,bumpScale:.04,roughness:.55}))
  // Label of the rescue equipment locker, without the operator's mark.
  kit.sign('locker',canvasMap(128,416,(c,w,h)=>{
    c.fillStyle='#1c4f9c';c.fillRect(0,0,w,h)
    c.strokeStyle='#f1f4f6';c.lineWidth=9;c.beginPath();c.arc(64,58,43,0,Math.PI*2);c.stroke()
    c.fillStyle='#f1f4f6';c.fillRect(55,34,18,48);c.fillRect(40,49,48,18)
    c.fillRect(38,138,52,262)
    c.fillStyle='#b3292a';c.font='700 34px '+stationFont(false,'구호장비함')
    c.textAlign='center';c.textBaseline='middle'
    for(const [i,t] of [...'구호장비함'].entries())c.fillText(t,64,167+i*51)
  }),.74)
}
/** Physical length of one texture repeat, in metres. */
export const finishPitch={paving:1.6,'wall-square':.8,'wall-brick':.4,'wall-upright':.4,'wall-panel':1.2,'ceiling-panel':1.2} as const

/** Moulded plastic seats fixed to a ledge along the wall. Photographs of
 * Muakjae, Apgujeong, Sinsa, Yangjae and Ichon with the screen doors in place.
 * The wall is on the s side of x. */
export function bucketSeats(b:Batch,d:number,x:number,s:number,f:number,seats:readonly string[],ledge='#cfccc2'){
  const pitch=.56,length=seats.length*pitch,wall=x+s*.5
  b.box('base',d,wall-s*.25,f+.17,.5,.34,length+.16,parseInt(ledge.slice(1),16))
  b.box('rubber',d,wall-s*.25,f+.05,.51,.1,length+.17,0x25282b)
  seats.forEach((color,i)=>{
    const at=d+(i-(seats.length-1)/2)*pitch
    // Front lip, hollow, back and rolled top of one shell. The back of the
    // shell faces the wall and is left out.
    b.sweep('paint',at-.225,at+.225,([[.55,.36],[.57,.4],[.53,.435],[.34,.405],[.22,.43],[.14,.56],[.09,.77],[.05,.79]] as const)
      .map(([u,h]):[number,number]=>[wall-s*u,f+h]),parseInt(color.slice(1),16))
    for(const o of [-1,1])b.box('paint',at+o*.225,wall-s*.31,f+.41,.42,.07,.02,parseInt(color.slice(1),16))
  })
  b.face('shadow',d,wall-s*.3,f+.03,1.2,length+.7,0,0xffffff,-HALF)
}

/** Folded steel stools in front of the wall at the rebuilt stops of Line 1
 * (#1299, #2096, #21089). Open towards the platform. */
export function steelStools(b:Batch,d:number,x:number,f:number){
  for(const o of [-1.95,-.65,.65,1.95]){
    b.box('steel',d+o,x,f+.43,.4,.02,.46,0xc3c6c6)
    for(const q of [-1,1])b.box('steel',d+o+q*.22,x,f+.21,.4,.42,.02,0xaeb2b2)
    b.face('shadow',d+o,x,f+.03,.9,.9,0,0xffffff,-HALF)
  }
}

type DoorFinish={head:number,frame:number,glass:number}
const pale:DoorFinish={head:0xf1f2f1,frame:0xc6cac8,glass:0x7da7a5}
const dark:DoorFinish={head:0xf1f2f1,frame:0x4b4d50,glass:0x8b9698}
const grey:DoorFinish={head:0x8d9397,frame:0x9fb0ae,glass:0x7da7a5}
/** Full-height screens differ by installer. Lines 3 and 4 have black
 * frames, 5 and 7 pale ones, 6 and 8 a grey head with the names in white. */
export function doorFinish(route:string,id:string):DoorFinish|undefined{
  // White heads on Line 1. Frames are bare metal at Jongno 3-ga (#26214),
  // City Hall (#24852) and Seoul (#25566), dark at the other stops.
  if(/^K1/.test(route))return ['130','132','133'].includes(id)?{...dark,frame:0xb4b8b8}:dark
  if(/^K[34]/.test(route))return dark
  if(/^K[57]/.test(route))return pale
  if(/^K[68]/.test(route))return Number(id)<810?pale:grey
  if(/^K2/.test(route))return {...pale,frame:0x8e9295,glass:0x8b9da0}
}

/** Second-phase platforms lay red studs across each doorway. Dark arrows at
 * both ends point to the train and one in the middle points out of it.
 * Information screens hang over the doors, turned along the platform.
 * Lines opened since 2016 lay yellow studs in front of the doors only.
 * Songjeong, Junggok, Taereung and Children's Grand Park photographs in
 * docs/seoul-underground-platforms.md. Sizes are read off the doors. */
export function doorwayMarks(b:Batch,positions:number[],edge:number,s:number,f:number,width:number,y:number,pads=false,screens=true){
  const near=edge+s*(pads?.45:.488),far=edge+s*(pads?1.05:.792),h=f+.018,half=width/2+(pads?.2:0)
  positions.forEach((d,i)=>{
    b.sweep(pads?'bumps':'door-studs',d-half,d+half,[[near,h],[far,h]],pads?0xffffff:0xb9626b,pads?.3:.304,2)
    // Broad end on one edge of the studs, point towards the other.
    const arrow=(at:number,base:number,tip:number,span:number,color:number)=>{
      const p=(v:number,x:number)=>b.coord(at+v,x,h+.003)
      b.quad('base',p(-span,base),p(-.004,tip),p(.004,tip),p(span,base),color)
    }
    for(const o of [-1,1])arrow(d+o*(half-.14),far,far-s*.21,.13,0x3a383b)
    arrow(d,near,near+s*.21,.13,0x3a383b)
    if(pads||!screens||i%4!==1||i+1>=positions.length)return
    const at=(d+positions[i+1])/2,x=edge+s*.66,top=f+3.02
    for(const o of [-1,1]){
      // A pair back to back, both leaning over the queue.
      const yaw=s*(HALF+o*.72),tilt=.4,u=at+o*.2
      b.box('rubber',u,x,top,.56,.37,.07,0x24272a,yaw,tilt)
      const n=Math.cos(tilt)*.037
      b.box('paint',u-Math.cos(yaw)*n,x+Math.sin(yaw)*n,top-Math.sin(tilt)*.037,.5,.3,.006,0x16283a,yaw,tilt)
    }
    b.box('steel',at,x,(top+.1+y)/2,.045,y-top-.1,.045,0x34373a)
  })
}
