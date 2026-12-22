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
type Row={route:string,ids:string[],wall?:Wall,posts?:Posts,clad?:'tile'|'panel'|'steel',radius?:number,guide?:boolean,doors?:'studs'|'pads',seats?:string[],seatsBack?:string[],ledge?:string}
export type Finish=Readonly<{wall:Wall,posts:Posts,clad:'tile'|'panel'|'steel',radius:number,round?:boolean,guide:boolean,
  /** Marking at the doors: red studs in the strip, or yellow pads without a strip. */
  doors?:'studs'|'pads',wood:boolean,cabinet:boolean,
  /** Colours of moulded single seats on the wall ledge, in order. */
  seats?:readonly string[],
  /** The platform of trains towards the first stop, where it differs. */
  seatsBack?:readonly string[],ledge?:string,
  /** Barrier on the platform edge where no train stops. */
  through?:'rail'|'glass'|'mesh'}>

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
/** Daytime photographs of these lines show the platform tubes switched off. */
export const unlitByDay=(route:string)=>/^K[cf]/.test(route)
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

/** Bent tube rails beside a track where no train stops. Each length stops short of the
 * door positions, where the platform is left open. s points inwards. */
export function throughRail(b:Batch,doors:readonly number[],start:number,end:number,edge:number,s:number,f:number,width:number,kind:'rail'|'glass'|'mesh'){
  const x=edge+s*.21,steel=0xa9adad,at=[...doors].sort((p,q)=>p-q)
  // Carry the same rhythm to both ends of the platform.
  while(at[0]-4.9>start)at.unshift(at[0]-4.9)
  while(at[at.length-1]+4.9<end)at.push(at[at.length-1]+4.9)
  const tube=(a:number,z:number,h:number,r=.022)=>b.sweep('steel',a,z,[[x-r,f+h-r],[x-r,f+h+r],[x+r,f+h+r],[x+r,f+h-r],[x-r,f+h-r]],steel)
  for(let i=1;i<at.length;i++){
    const a=at[i-1]+width/2+.18,z=at[i]-width/2-.18
    if(z-a<.9)continue
    tube(a+.12,z-.12,1.16)
    if(kind==='rail')for(const h of [.42,.79])tube(a,z,h,.014)
    for(const [d,o] of [[a,1],[z,-1]]){
      b.pole('steel',d,x,f+.52,.023,1.04,steel)
      b.rod('steel',b.coord(d,x,f+1.03),b.coord(d+o*.13,x,f+1.16),.044,steel)
      b.box('steel',d,x,f+.012,.13,.024,.13,0x8d9192)
    }
    if(z-a>2.4)b.pole('steel',(a+z)/2,x,f+.58,.021,1.14,steel)
    if(kind==='rail')continue
    tube(a,z,.17,.014)
    b.sweep('paint',a+.05,z-.05,[[x,f+.2],[x,f+1.08]],kind==='glass'?0xb9cfc6:0x86b79a)
  }
}

/** Undefined for the Tokyo lines, which keep their own finishes. */
export function platformFinish(route:string,id:string,side:number):Finish|undefined{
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
    ...known.get(route.slice(0,2)+'/'+id)
  }
}

const tone=['#eeeeec','#e6e6e4','#ebebe9','#e3e3e1']
/** Materials drawn by finishMaterials(). */
/** Multiplies the yellow tactile sheets. Matched to platform photographs by eye. */
export const tactileTint=0xf0cc9c
export const finishKeys:readonly string[]=['paving','paving-open','wall-square','wall-brick','wall-upright','wall-panel','ceiling-panel','post-tile','post-tile-flat','locker','ui-exit','ui-way','door-studs','roof-deck','canopy-lamp']
/** Surfaces calls this on the first request. Tokyo never draws them. */
export function finishMaterials(kit:Surfaces){
  // Trapezoidal ribs of a steel roof deck, 0.2 m apart. V runs along the track.
  const deck=kit.keep(canvasMap(64,256,(c,w)=>{
    for(let i=0;i<4;i++)for(const [y,height,color] of [[0,26,'#f3f3f1'],[26,9,'#a9aaa9'],[35,20,'#cfd0ce'],[55,9,'#dfe0de']] as const){
      c.fillStyle=color;c.fillRect(0,i*64+y,w,height)
    }
  }))
  deck.wrapS=deck.wrapT=T.RepeatWrapping
  // Tubes under an open roof. World switches them off by day.
  kit.set('canopy-lamp',new T.MeshBasicMaterial({color:new T.Color(3.6,3.56,3.39)}))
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
  // U runs up the wall and V along the track.
  const tiles=(name:string,rows:number,columns:number,joint:number,color:string,bond=false,roughness=.31,bed=joint)=>{
    const map=kit.keep(canvasMap(256,256,(c,w,h)=>{
      c.fillStyle=color;c.fillRect(0,0,w,h)
      const u=w/rows,v=h/columns
      for(let i=0;i<rows;i++){
        const shift=bond&&i%2?v/2:0
        for(let j=-1;j<columns;j++){
          c.fillStyle=tone[(i*3+(j+columns)%columns*2)%4]
          c.fillRect(i*u+joint/2,j*v+shift+bed/2,u-joint,v-bed)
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
  const post=tiles('post-tile',4,4,3,'#59554e',false,.31,1.6)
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
  // Way out posts and wall panels of the Ui-Sinseol Line, black on yellow.
  const up=(c:CanvasRenderingContext2D,x:number,y:number,r:number,turn:number)=>{
    c.save();c.translate(x,y);c.rotate(turn);c.strokeStyle='#1d1e20';c.lineWidth=r*.2;c.beginPath()
    c.moveTo(0,r);c.lineTo(0,-r);c.moveTo(-r*.7,-r*.3);c.lineTo(0,-r);c.lineTo(r*.7,-r*.3);c.stroke();c.restore()
  }
  kit.sign('ui-exit',canvasMap(96,464,(c,w,h)=>{
    c.fillStyle='#ecb81c';c.fillRect(0,0,w,h);up(c,48,52,27,0)
    c.fillStyle='#1d1e20';c.textAlign='center';c.textBaseline='middle'
    c.font='700 52px '+stationFont(false,'나가는곳')
    for(const [i,t] of [...'나가는곳'].entries())c.fillText(t,48,138+i*62)
    c.font='600 25px '+stationFont(false,'Exit');c.fillText('Exit',48,384)
    c.font='500 21px '+stationFont(false,'出口');c.fillText('出口',48,420)
  }),.8)
  kit.sign('ui-way',canvasMap(168,512,(c,w,h)=>{
    c.fillStyle='#ecb81c';c.fillRect(0,0,w,h);up(c,84,70,34,-Math.PI/4)
    c.fillStyle='#1d1e20';c.textAlign='center';c.textBaseline='middle'
    c.font='700 31px '+stationFont(false,'나가는 곳');c.fillText('나가는 곳',84,168)
    c.font='500 21px '+stationFont(false,'Exit');c.fillText('Exit  出口',84,204)
  }),.8)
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

type DoorFinish={head:number,frame:number,glass:number,
  /** Height of the coloured strip under the head, where it is broad. */
  strip?:number
  /** Warning bar across every pane. */
  bar?:number}
const pale:DoorFinish={head:0xf1f2f1,frame:0xc6cac8,glass:0x7da7a5}
const dark:DoorFinish={head:0xf1f2f1,frame:0x4b4d50,glass:0x8b9698}
// Ui-Sinseol Line: charcoal head over a lime strip, white frames and a red
// bar on smoked glass at all thirteen stations.
const lime:DoorFinish={head:0x4a5156,frame:0xe0e2e1,glass:0x6d787c,strip:.105,bar:0xb23a40}
// Gyeongui Line below ground: grey head, near-black frames, smoked glass.
const slate:DoorFinish={head:0x7b8187,frame:0x474b50,glass:0x6a7577}
const grey:DoorFinish={head:0x8d9397,frame:0x9fb0ae,glass:0x7da7a5}
/** Full-height screens differ by installer. Lines 3 and 4 have black
 * frames, 5 and 7 pale ones, 6 and 8 a grey head with the names in white. */
export function doorFinish(route:string,id:string):DoorFinish|undefined{
  if(/^K[34]/.test(route))return dark
  if(route==='Kl')return lime
  if(route==='Kc')return slate
  if(/^K[57]/.test(route))return pale
  if(/^K[68]/.test(route))return Number(id)<810?pale:grey
  if(/^K2/.test(route))return {...pale,frame:0x8e9295,glass:0x8b9da0}
}

/** Shade of a lintel that carries its station names without a backing plate. */
export function lintel(route:string,id:string){
  const finish=doorFinish(route,id)
  return finish&&(finish.head===grey.head?'grey':'pale') as 'grey'|'pale'|undefined
}

/** Second-phase platforms lay red studs across each doorway. Dark arrows at
 * both ends point to the train and one in the middle points out of it.
 * Information screens hang over the doors, turned along the platform.
 * Lines opened since 2016 lay yellow studs in front of the doors only. So do
 * most Korail platforms rebuilt with screen doors, in a single row.
 * Songjeong, Junggok, Taereung and Children's Grand Park photographs in
 * docs/seoul-underground-platforms.md. Sizes are read off the doors. */
export function doorwayMarks(b:Batch,positions:number[],edge:number,s:number,f:number,width:number,y:number,pads:boolean|'single'=false,screens=true){
  const near=edge+s*(pads?.45:.488),far=edge+s*(pads==='single'?.754:pads?1.05:.792),h=f+.018,half=width/2+(pads?.2:0)
  positions.forEach((d,i)=>{
    b.sweep(pads?'bumps':'door-studs',d-half,d+half,[[near,h],[far,h]],pads?tactileTint:0xb9626b,pads?.3:.304,2)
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
