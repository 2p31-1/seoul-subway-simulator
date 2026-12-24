import * as T from 'three'
import {HALF,random,type Batch} from './geometry.ts'
import {canvasMap,type Surfaces} from './materials.ts'
import {stationFont} from './koreanSigns.ts'
import {doorHead,doorPanes} from './stations/door-heads.ts'
import rows from '../../native/metal/src/port/data/platform-finish.json' with {type:'json'}

// Masonry shared by the underground platforms. Joints are printed at a
// physical pitch, so a survey colour is the colour of the stone itself.
// Sizes are read off platform photographs against the 2.1 m door leaves.
export type Wall='square'|'mosaic'|'hex'|'brick'|'course'|'upright'|'wide'|'panel'|'sheet'|'ribbed'|'marble'|'granite'|'speckle'|'board'
export type Clad='tile'|'small'|'bond'|'brick'|'panel'|'steel'|'marble'|'stone'|'reed'
/** Tile floors of Line 2, drawn by stations/line2-finish.ts. */
export type Floor='terrazzo'|'octagon'|'steps'|'quarry'|'pavers'|'small'|'square'
/** `foot` is one square pier where the stairs land. */
export type Posts='all'|'stairs'|'foot'|'none'
/** `facing` holds the columns of the platform against the wall where a station
 * has both an island and a side platform. */
type Row={route:string,ids:string[],wall?:Wall,posts?:Posts,facing?:Posts,/** One line of columns along the middle of an island. 'centre' also joins them on the floor. */row?:1|'centre',/** Every third column is painted in the first colour with upright bands of the others in turn. */stripes?:string[],/** A stout round column stands at the foot of the stairs, with a painted hoop in this colour. */drum?:string,clad?:Clad,radius?:number,/** Square head that spreads under the ceiling. */capital?:boolean,/** Colour of backless timber slab benches. */slab?:string,guide?:boolean,doors?:'studs'|'pads'|'line',patch?:boolean,lead?:boolean,floor?:Floor,inlay?:string,seats?:string[],seatsBack?:string[],ledge?:string,ledgeTop?:string,stools?:boolean,vending?:string,hoops?:boolean,bandHeight?:number,collar?:boolean,seams?:true,narrow?:true}
export type Finish=Readonly<{wall:Wall,posts:Posts,row?:1|'centre',stripes?:string[],drum?:string,clad:Clad,radius:number,capital?:boolean,slab?:string,round?:boolean,guide:boolean,
  /** Marking at the doors: red studs in the strip, yellow pads without a strip,
   * or a strip that stays yellow. */
  doors?:'studs'|'pads'|'line',
  /** A second row of yellow slabs behind the studs of every door. */
  patch?:boolean,
  /** Ribbed slabs from the door nearest the stairs to their first step. */
  lead?:boolean,wood:boolean,cabinet:boolean,ceiling:number,floor?:Floor,inlay?:string,
  /** Colours of moulded single seats on the wall ledge, in order. */
  seats?:readonly string[],
  /** The platform of trains towards the first stop, where it differs. */
  seatsBack?:readonly string[],ledge?:string,ledgeTop?:string,
  /** Separate stools of folded steel sheet instead of a bench. */
  stools?:boolean
  /** Barrier on the platform edge where no train stops. */
  through?:'rail'|'bars'|'glass'|'mesh'|'smoke',
  /** A yellow tactile line runs inside the railing where no train stops. */
  trail?:boolean,
  /** Drinks machine of this colour and a glazed bottle bank by the wall. */
  vending?:string,
  /** Two polished steel hoops round tiled columns. */
  hoops?:boolean,
  /** Middle of the coloured band above the platform, 2.36 m otherwise. */
  bandHeight?:number,
  /** Glossy panels with four upright joints round a column. */
  seams?:true,
  /** Tiles 7 cm wide round a column, 10 cm otherwise. */
  narrow?:true,
  /** Raised rings under the ceiling. */
  collar?:boolean,
  /** Height of the metal foot of a column. */
  plinth?:number}>

const known=new Map<string,Omit<Row,'route'|'ids'>>()
for(const {route,ids,...row} of rows as Row[])for(const id of ids){
  // Branch and express services share the stations of their line.
  // A row that names a branch stays with that branch.
  const key=route+'/'+id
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
/** Open platforms with orange pads at the doors and no line along them: the
 * Gyeonggang line, the Suin line outside its stretch shared with Line 4,
 * Cheongnyangni, Wangsimni and Gwanggyo. Photographs 362, 371 to 373, 583,
 * 4224, 6023, 18820, 29122, 30122, 30127, 39003, 40746 and 46508. */
export const orangePads=(route:string,id:string)=>route==='Kh'||route==='Kg'&&id==='D19'||
  route==='Kd'&&(id==='K209'||id==='K210'||+id.slice(1)>=248&&+id.slice(1)<=250||+id.slice(1)>=259&&+id.slice(1)<=267)
/** Gyeonggang open platforms use the same slab benches in a redder varnish. */
export const slabRoute=(route:string)=>railwayOpen(route)||route==='Kh'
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
export function throughRail(b:Batch,doors:readonly number[],start:number,end:number,edge:number,s:number,f:number,width:number,kind:'rail'|'bars'|'glass'|'mesh'|'smoke'){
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
    if(kind==='bars'){
      // Upright bars between two tubes at Neunggok and Mangu (27939, 26728).
      const n=Math.round((z-a)/.17)
      tube(a,z,1.02,.012)
      for(let k=1;k<n;k++)b.box('steel',a+(z-a)*k/n,x,f+.595,.018,.85,.018,steel)
      continue
    }
    b.sweep('paint',a+.05,z-.05,[[x,f+.2],[x,f+1.08]],kind==='glass'?0xb9cfc6:kind==='smoke'?0x4d6063:0x86b79a)
  }
}
/** Square column head, flared from the shaft to a flat slab at `top`. */
export function columnHead(b:Batch,d:number,x:number,top:number,r:number,color:number){
  const low=r+.03,high=r+.24,y=top-.46,h=top-.13
  const at=(k:number,s:number,v:number)=>b.coord(d+[1,1,-1,-1][k%4]*s,x+[-1,1,1,-1][k%4]*s,v)
  for(let k=0;k<4;k++)b.quad('base',at(k,low,y),at(k+1,low,y),at(k+1,high,h),at(k,high,h),color)
  b.box('base',d,x,top-.065,high*2,.13,high*2,color)
}

/** Jonggak: only the platform towards Cheongnyangni has large panels (#53,
 * #62, 2024); the other one kept its bricks (#33742). */
export const refaced=(route:string,id:string,dir:number)=>route.startsWith('K1')&&id==='131'&&dir<0
/** Undefined for the Tokyo lines, which keep their own finishes. */
export function platformFinish(route:string,id:string,side:number,dir=1):Finish|undefined{
  if(!route.startsWith('K'))return
  const {facing,...own}={...known.get(route.slice(0,2)+'/'+id),...route.length>2?known.get(route+'/'+id):undefined}
  const second=secondPhase(route,id),metro=/^K[1-4]/.test(route)
  return {
    wall:route.startsWith('K2')?'brick':route==='Kl'?'sheet':second||metro||route==='Ka'?'square':'panel',
    // Side platforms only widen around columns where the stairs come down.
    posts:side<0?'stairs':'all',
    clad:second||/^K[34]/.test(route)?'tile':'panel',
    radius:second?.53:metro?.48:.44,
    round:second||route==='K3'||undefined,
    // Columns of lines 7 and 8 stand on a low foot in every photograph.
    plinth:/^K[78]/.test(route)?.1:undefined,
    guide:!second&&!metro&&!/^K[ailn]$/.test(route),doors:second?'studs':/^K[ilmn]$/.test(route)?'pads':undefined,wood:second,cabinet:second||metro,
    // The ceilings of lines 5 and 6 were read under lit lamps. The lamps of the
    // scene shine down on the floor, see docs/seoul-platform-form.md.
    // White metal panels, nearly as bright as the walls (30627, 30630).
    ceiling:/^K[56]/.test(route)?1.5:route==='Kl'?1.3:1,
    ...own,...side<0&&facing?{posts:facing}:{},
    ...refaced(route,id,dir)?{wall:'panel' as const}:{}
  }
}

const tone=['#eeeeec','#e6e6e4','#ebebe9','#e3e3e1']
/** Materials drawn by finishMaterials(). */
/** Multiplies the yellow tactile sheets. Matched to platform photographs by eye. */
export const tactileTint=0xf0cc9c
export const finishKeys:readonly string[]=['paving','paving-gloss','paving-open','wall-square','wall-mosaic','wall-hex','wall-brick','wall-course','wall-upright','wall-wide','wall-clay','post-clay','wall-herringbone','wall-rubble','wall-panel','wall-sheet','wall-ribbed','wall-marble','wall-granite','wall-speckle','wall-board','ceiling-panel','ceiling-board','ceiling-boss','post-tile','post-tile-flat','post-small','post-bond','post-brick','post-brick-flat','post-marble','post-stone','post-reed','locker','ui-exit','ui-way','door-studs','roof-deck','canopy-lamp','gate-arm','glint','wave-tile','cable-tray','front-panel','caution-plate','phone-plate']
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
  // Tubes under an open roof. World switches them off by day.
  kit.set('canopy-lamp',new T.MeshBasicMaterial({color:new T.Color(3.6,3.56,3.39)}))
  // The mirror image of one tube in polished stone: a bright core that
  // breaks up towards both ends, and a wide faint glow.
  const glint=kit.keep(canvasMap(64,128,(c,w,h)=>{
    for(let y=0;y<h;y++){
      const v=Math.min(1,Math.min(y,h-1-y)/(h*.2)),fade=v*v*(3-2*v)
      const row=c.createLinearGradient(0,0,w,0)
      for(const [at,k] of [[0,0],[.25,.1],[.38,.3],[.46,.95],[.54,.95],[.62,.3],[.75,.1],[1,0]])
        row.addColorStop(at,'rgba(255,255,255,'+(k*fade).toFixed(3)+')')
      c.fillStyle=row;c.fillRect(0,y,w,1)
    }
  }))
  kit.set('glint',new T.MeshBasicMaterial({map:glint,transparent:true,opacity:.34,depthWrite:false,blending:T.AdditiveBlending}))
  // Arms and flaps of the fare gates. People walk through them.
  kit.set('gate-arm',new T.MeshStandardMaterial({roughness:.3,metalness:.15}))
  kit.set('roof-deck',new T.MeshStandardMaterial({map:deck,roughness:.6,metalness:.1}))
  // Lacquered boards of a platform ceiling, 0.3 m wide with an open joint.
  const boards=kit.keep(canvasMap(64,256,(c,w)=>{
    for(let i=0;i<4;i++)for(const [y,height,color] of [[0,6,'#1d1a18'],[6,3,'#a5a29f'],[9,46,['#ecebe9','#e2e0de','#f0efed','#e6e4e2'][i]],[55,9,'#c4c2bf']] as const){
      c.fillStyle=color;c.fillRect(0,i*64+y,w,height)
    }
  }))
  boards.wrapS=boards.wrapT=T.RepeatWrapping
  kit.set('ceiling-board',new T.MeshStandardMaterial({map:boards,roughness:.34,metalness:.08}))
  // Pressed ceiling panel with one shallow round boss, lit from the doors.
  const boss=kit.keep(canvasMap(128,128,(c,w,h)=>{
    c.fillStyle='#8d8b88';c.fillRect(0,0,w,h)
    c.fillStyle='#e4e3e0';c.fillRect(1.5,1.5,w-3,h-3)
    for(const [r,from,to] of [[54,'#fbfbfa','#b9b7b3'],[46,'#cbc9c5','#f4f3f1']] as const){
      const g=c.createLinearGradient(w/2-r,0,w/2+r,0)
      g.addColorStop(0,from);g.addColorStop(1,to)
      c.fillStyle=g;c.beginPath();c.arc(w/2,h/2,r,0,Math.PI*2);c.fill()
    }
  }))
  boss.wrapS=boss.wrapT=T.RepeatWrapping
  kit.set('ceiling-boss',new T.MeshStandardMaterial({map:boss,roughness:.42}))
  // 16 stones on 512 px. Polished granite and terrazzo keep a fine speckle.
  // The joints are twice as wide here as the 3 mm of the photographs (26802,
  // 30121, 42796), and so drawn half as dark.
  const paving=kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#b4b2ae';c.fillRect(0,0,w,h)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=tone[(i*3+j*2+(i*j)%3)%4];c.fillRect(i*128+1,j*128+1,126,126)
    }
    const rng=random(619)
    for(let n=0;n<6800;n++){
      c.fillStyle=['#5552','#fff4','#7a6f6528'][n%3]
      c.fillRect(rng()*w,rng()*h,1+rng(),1+rng())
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
  const tiles=(name:string,rows:number,columns:number,joint:number,color:string,bond=false,roughness=.31,course=joint)=>{
    const map=kit.keep(canvasMap(256,256,(c,w,h)=>{
      c.fillStyle=color;c.fillRect(0,0,w,h)
      const u=w/rows,v=h/columns
      for(let i=0;i<rows;i++){
        const shift=bond&&i%2?v/2:0
        for(let j=-1;j<columns;j++){
          c.fillStyle=tone[(i*3+(j+columns)%columns*2)%4]
          c.fillRect(i*u+joint/2,j*v+shift+course/2,u-joint,v-course)
        }
      }
    }))
    map.wrapS=map.wrapT=T.RepeatWrapping
    kit.set(name,new T.MeshStandardMaterial({map,roughness,metalness:.02}))
    return map
  }
  paving.wrapS=paving.wrapT=T.RepeatWrapping
  kit.set('paving',new T.MeshStandardMaterial({map:paving,roughness:.33}))
  // Mirror-polished granite of Shinbundang, Bundang, Gyeonggang and GTX-A. It throws back the
  // separate ceiling lights instead of a broad sheen.
  kit.set('paving-gloss',new T.MeshStandardMaterial({map:paving,color:0xdcdbd9,roughness:.09,metalness:.05}))
  // Open platforms are walked on in the rain. The same stone has lost its polish.
  kit.set('paving-open',new T.MeshStandardMaterial({map:paving,color:0xd2d2d0,roughness:.74}))
  const square=tiles('wall-square',4,4,2.6,'#55534e')
  // Chungmuro, line 4: the same square tile at half the size.
  kit.set('wall-mosaic',new T.MeshStandardMaterial({map:square,roughness:.31,metalness:.02}))
  // Gangnam: hexagons 6 cm across. Seven in a row and eight rows fill a
  // square within one per cent.
  const hex=kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#5a5853';c.fillRect(0,0,w,h)
    const rng=random(222),wide=w/7,tall=h/8,r=tall/1.5-2.2
    for(let j=0;j<8;j++)for(let i=0;i<7;i++){
      c.fillStyle=tone[Math.floor(rng()*4)]
      const y=(j+.5)*tall
      // Tiles cut by an edge continue at the opposite one.
      for(const x of [(i+.5+j%2/2)*wide,(i-6.5+j%2/2)*wide])for(const v of [y,y-h,y+h]){
        if(x<-wide||v<-tall||v>h+tall)continue
        c.beginPath()
        for(let k=0;k<6;k++)c.lineTo(x+r*Math.sin(k*Math.PI/3),v+r*Math.cos(k*Math.PI/3))
        c.fill()
      }
    }
  }))
  hex.wrapS=hex.wrapT=T.RepeatWrapping
  kit.set('wall-hex',new T.MeshStandardMaterial({map:hex,roughness:.27,metalness:.02}))
  tiles('wall-brick',4,2,3,'#5c5a55',true)
  // Daecheong lays the same tile without a bond, Hangnyeoul on end.
  tiles('wall-course',4,2,3.6,'#3f3e3b')
  tiles('wall-upright',2,4,3.6,'#3f3e3b')
  tiles('wall-wide',3,2,2.2,'#55534e')
  tiles('wall-panel',2,1,1.6,'#6c6b69')
  // Glazed metal sheets of the Ui-Sinseol Line, 0.72 m by 1.6 m with open
  // dark joints (965, 32957).
  tiles('wall-sheet',2,1,2.6,'#46484b',false,.16,2.2)
  // Red bricks of Taepyeong (photograph 569), 0.055 x 0.147 m. Pairs lie
  // crosswise at 45 degrees and leave a small grey square at every corner.
  // One cell is half a pair's length and width, so the pattern repeats every
  // two cell diagonals, four of which make this square.
  const herring=kit.keep(canvasMap(512,512,(c,w)=>{
    c.fillStyle='#6f6a62';c.fillRect(0,0,w,w)
    const cell=w/(2*Math.SQRT2),long=cell*1.114,wide=cell*.886,joint=w*.017
    c.save();c.rotate(Math.PI/4)
    for(let i=-1;i<5;i++)for(let j=-4;j<4;j++){
      const across=(i+j)&1,p=((i-j)%4+4)%4,q=((i+j)%4+4)%4
      for(const o of [-1,1]){
        c.fillStyle=['#7c4436','#794134','#7f4739','#774033'][(p+q*3+(o>0?2:0))%4]
        const l=long-joint,t=wide/2-joint,u=i*cell,v=j*cell
        if(across)c.fillRect(u+o*wide/4-t/2,v-l/2,t,l)
        else c.fillRect(u-l/2,v+o*wide/4-t/2,l,t)
      }
    }
    c.restore()
  }))
  herring.wrapS=herring.wrapT=T.RepeatWrapping
  kit.set('wall-herringbone',new T.MeshStandardMaterial({map:herring,roughness:.62}))
  // Moulded concrete of Sindundoyechon in rows of lobed stones, about
  // 0.4 × 0.34 m, on 2 m panels. U runs up the wall and V along the track.
  const rubble=kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#cbc6bf';c.fillRect(0,0,w,h)
    const rng=random(416),u=w/6,v=h/5
    for(let n=0;n<5200;n++){c.fillStyle=n%2?'#fff3':'#5a554f2e';c.fillRect(rng()*w,rng()*h,2,2)}
    // Every stone hangs into the row below and leans to one side.
    const seam=(i:number,j:number)=>(j+(i%2)*.46+[.1,-.13,.04,.16,-.08][(i*2+j+5)%5])*v
    c.lineWidth=6
    for(const [shift,color] of [[2.5,'#e6e2dc'],[0,'#8b857d']] as const){
      c.strokeStyle=color
      for(let i=0;i<6;i++)for(let j=-1;j<6;j++){
        const a=seam(i,j)+shift,b=seam(i,j+1)+shift,x=i*u+shift,sag=u*[.3,.12,.24,.05][(i+j*3+4)%4]
        c.beginPath();c.moveTo(x,a);c.quadraticCurveTo(x-sag,(a+b)/2,x,b)
        c.moveTo(x,a);c.bezierCurveTo(x+u*.34,a+v*.2,x+u*.6,a-v*.12,x+u,a+v*.05);c.stroke()
      }
    }
    c.fillStyle='#8b857d';c.fillRect(0,0,4,h);c.fillRect(0,0,w,4)
  }))
  rubble.wrapS=rubble.wrapT=T.RepeatWrapping
  kit.set('wall-rubble',new T.MeshStandardMaterial({map:rubble,bumpMap:rubble,bumpScale:1.4,roughness:.93}))
  // Clay strips of Sunae, 0.1 × 0.3 m, on the stair walls and round the
  // columns. A strip keeps its colour from row to row (photographs 365, 3478).
  for(const upright of [true,false]){
    const clay=kit.keep(canvasMap(384,256,(c,w,h)=>{
      c.fillStyle='#6d655d';c.fillRect(0,0,w,h)
      const tone=[['#7b4841','#74443d','#7f4f47'],['#b8a988','#b1a17f','#bdb094'],['#86745f','#7d6c5a','#8b7a68'],['#6c5349','#75594f','#644c44']]
      const rng=random(229),wide=upright?h/12:w/12,tall=upright?w/4:h/4
      for(let i=0;i<4;i++)for(let j=0;j<12;j++){
        c.fillStyle=tone[j%4][Math.floor(rng()*3)]
        const u=i*tall+1.6,v=j*wide+1.2
        if(upright)c.fillRect(u,v,tall-3.2,wide-2.4);else c.fillRect(v,u,wide-2.4,tall-3.2)
      }
    }))
    clay.wrapS=clay.wrapT=T.RepeatWrapping
    if(!upright)clay.repeat.set(3,2.6)
    kit.set(upright?'wall-clay':'post-clay',new T.MeshStandardMaterial({map:clay,roughness:.34,metalness:.02}))
  }
  // Folded steel sheet, one rib every 3 cm along the track.
  const ribs=kit.keep(canvasMap(8,256,(c,w,h)=>{
    for(let y=0;y<h;y++){
      const v=Math.round(214+26*Math.sin(Math.PI*2*y/16))
      c.fillStyle=`rgb(${v},${v},${v})`;c.fillRect(0,y,w,1)
    }
  }))
  ribs.wrapS=ribs.wrapT=T.RepeatWrapping
  kit.set('wall-ribbed',new T.MeshStandardMaterial({map:ribs,roughness:.38,metalness:.12}))
  tiles('ceiling-panel',2,1,1.4,'#8c8a86',false,.82)
  // Upright boards 0.45 m wide that run from the skirting to the ceiling.
  const board=kit.keep(canvasMap(64,256,(c,w)=>{
    c.fillStyle='#5b5955';c.fillRect(0,0,w,256)
    for(const i of [0,1]){c.fillStyle=tone[i*2];c.fillRect(0,i*128+1.5,w,125)}
  }))
  board.wrapS=board.wrapT=T.RepeatWrapping
  kit.set('wall-board',new T.MeshStandardMaterial({map:board,roughness:.36,metalness:.02}))
  // Veined slabs, 0.6 × 0.3 m on a 2.4 m repeat. The veins of each slab
  // wander at their own slant, as if the stones were laid without matching.
  const marble=kit.keep(canvasMap(1024,1024,(c,w,h)=>{
    const rng=random(730),across=w/8,along=h/4
    c.fillStyle='#8f8882';c.fillRect(0,0,w,h)
    for(let i=0;i<8;i++)for(let j=0;j<4;j++){
      const x=i*across,y=((j+i%2/2)%4)*along
      const slant=(rng()-.5)*1.5+(rng()<.3?1.2:0),light=.5+rng()*.5
      // A slab that runs off the bottom edge continues at the top.
      for(const top of y+along>h?[y,y-h]:[y]){
        const seed=random(i*31+j*7+1)
        c.save();c.beginPath();c.rect(x+1,top+1,across-2,along-2);c.clip()
        c.fillStyle=light>.85?'#d5cfc8':light>.65?'#cac3bb':'#beb6ae';c.fillRect(x,top,across,along)
        c.translate(x+across/2,top+along/2);c.rotate(slant)
        for(let n=0;n<34;n++){
          const thin=seed()<.72,phase=seed()*6.28,sway=6+seed()*16,wave=.012+seed()*.02
          let u=(seed()*2-1)*210
          c.strokeStyle=['#857a72','#f1ede8','#a59a91','#5f5650','#ddd6ce'][Math.floor(seed()*5)]+(thin?'b0':'50')
          c.lineWidth=thin?.8+seed()*2.2:7+seed()*20
          c.beginPath()
          for(let v=-190;v<=190;v+=19){
            u+=(seed()-.5)*7
            c.lineTo(u+sway*Math.sin(v*wave+phase),v)
          }
          c.stroke()
        }
        c.restore()
      }
    }
  }))
  marble.wrapS=marble.wrapT=T.RepeatWrapping
  kit.set('wall-marble',new T.MeshStandardMaterial({map:marble,roughness:.24,metalness:.02}))
  // Speckled slabs of 0.4 × 0.8 m in running bond.
  const granite=kit.keep(canvasMap(512,512,(c,w,h)=>{
    const rng=random(645)
    c.fillStyle='#efeeec';c.fillRect(0,0,w,h)
    for(let n=0;n<15000;n++){
      c.fillStyle=['#8a8987','#ffffff','#b9b7b3','#5f5e5e'][n%4]+'99'
      c.fillRect(rng()*w,rng()*h,1+rng()*2.4,1+rng()*2.4)
    }
    c.fillStyle='#6d6b68'
    for(let i=0;i<4;i++){
      c.fillRect(i*w/4,0,2,h)
      for(let j=0;j<2;j++)c.fillRect(i*w/4,j*h/2+(i%2?h/4:0),w/4,2)
    }
  }))
  granite.wrapS=granite.wrapT=T.RepeatWrapping
  kit.set('wall-granite',new T.MeshStandardMaterial({map:granite,roughness:.36,metalness:.02}))
  // Square post 0.85 m wide. Each face of the unit box carries the whole map.
  const slab=kit.keep(marble.clone());slab.repeat.set(.35,1.2)
  kit.set('post-marble',new T.MeshStandardMaterial({map:slab,roughness:.24,metalness:.02}))
  // Polished speckled granite of the eight-sided posts at Nowon.
  const speckle=kit.keep(canvasMap(256,256,(c,w,h)=>{
    c.fillStyle='#d9d6d2';c.fillRect(0,0,w,h)
    const rng=random(713)
    for(let n=0;n<5200;n++){
      c.fillStyle=['#8a868370','#ffffff80','#5e5a5860','#b7a99c70'][n%4]
      c.fillRect(rng()*w,rng()*h,1+rng()*2.2,1+rng()*2.2)
    }
  }))
  speckle.wrapS=speckle.wrapT=T.RepeatWrapping;speckle.repeat.set(4,3)
  kit.set('post-stone',new T.MeshStandardMaterial({map:speckle,roughness:.3,metalness:.02}))
  // Flamed granite slabs, 0.6 × 1.2 m, at Bucheon City Hall and Sang-dong.
  const coarse=kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#e2dfdb';c.fillRect(0,0,w,h)
    const rng=random(756)
    for(let n=0;n<13000;n++){
      c.fillStyle=['#8f898478','#ffffff90','#5f5a5668','#c4b9ae80'][n%4]
      c.fillRect(rng()*w,rng()*h,1.5+rng()*2.6,1.5+rng()*2.6)
    }
    c.fillStyle='#4a4745';for(const x of [0,w/2])c.fillRect(x,0,3,h)
    c.fillRect(0,0,w/2,3);c.fillRect(w/2,h/2,w/2,3)
  }))
  coarse.wrapS=coarse.wrapT=T.RepeatWrapping
  kit.set('wall-speckle',new T.MeshStandardMaterial({map:coarse,roughness:.42,metalness:.02}))
  // Tiles of 0.1 × 0.2 m, U around the post and V up. The shaft carries its
  // own size in its coordinates, see tileShaft.
  const post=tiles('post-tile',4,4,5,'#57554f',false,.31,2.6)
  kit.set('post-tile-flat',new T.MeshStandardMaterial({map:post,roughness:.31,metalness:.02}))
  // Dongnimmun and Seoul Station: small square tiles.
  const small=kit.keep(post.clone())
  // 0.12 m high on a post that ends at the low ceiling.
  small.repeat.set(8.25,7)
  kit.set('post-small',new T.MeshStandardMaterial({map:small,roughness:.28,metalness:.02}))
  // Upright tiles of 0.07 × 0.2 m, each file half a tile off the next.
  tiles('post-bond',8,2,4,'#4d4b47',true).repeat.set(6,12)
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
  // Bricks of 0.2 × 0.07 m in running bond around the City Hall columns.
  const brick=kit.keep(canvasMap(256,256,(c,w,h)=>{
    c.fillStyle='#4d4b47';c.fillRect(0,0,w,h)
    for(let j=0;j<8;j++)for(let i=-1;i<2;i++){
      c.fillStyle=tone[(i+2+j*3)%4]
      c.fillRect(i*128+(j%2?64:0)+2,j*32+3,124,26)
    }
  }))
  brick.wrapS=brick.wrapT=T.RepeatWrapping
  // The drum is 4.1 m around and as tall as the shaft. A square shaft shows
  // one side at a time, just under 1 m wide.
  brick.repeat.set(10,6)
  kit.set('post-brick',new T.MeshStandardMaterial({map:brick,roughness:.5,metalness:.02}))
  const flat=kit.keep(brick.clone())
  flat.repeat.set(2,6)
  kit.set('post-brick-flat',new T.MeshStandardMaterial({map:flat,roughness:.5,metalness:.02}))
  // Glazed reeds in four browns stand around the columns of Sillim.
  const reed=kit.keep(canvasMap(256,16,(c,w,h)=>{
    const rng=random(230)
    c.fillStyle='#5f5146';c.fillRect(0,0,w,h)
    for(let i=0;i<32;i++){
      c.fillStyle=['#ece2d3','#8d7a66','#d3c4b0','#a99681','#ece2d3','#6f5e4f'][Math.floor(rng()*6)]
      c.fillRect(i*8+.6,0,6.8,h)
    }
  }))
  reed.wrapS=reed.wrapT=T.RepeatWrapping
  reed.repeat.set(3,1)
  kit.set('post-reed',new T.MeshStandardMaterial({map:reed,roughness:.36,metalness:.02}))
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
const shafts=new Map<string,T.BufferGeometry>()
/** Unit post whose tiles keep their size whatever its girth and height. Whole
 * tiles go round it, so no seam shows. */
export function tileShaft(radius:number,height:number,round:boolean,wide=.1){
  const around=round?Math.round(2*Math.PI*radius/wide)/4:Math.round(2*radius/.1)/4,up=Math.round(height/.05)/16,key=`${round}/${around}/${up}`
  let shape=shafts.get(key)
  if(!shape){
    shape=round?new T.CylinderGeometry(.5,.5,1,28,1):new T.BoxGeometry()
    const uv=shape.getAttribute('uv')
    for(let i=0;i<uv.count;i++)uv.setXY(i,uv.getX(i)*around,uv.getY(i)*up)
    shafts.set(key,shape)
  }
  return shape
}
/** Lamplight on the tiled columns of lines 5 and 6. Against the floor they were
 * a tenth darker than on six photographs. */
export const postLight=1.22
/** Lamplight on a wall as [height above the rail, level], from the skirting to
 * the slab. The walls of lines 5 and 6 are lit more evenly: on six platform
 * photographs the tiles low on the wall are as bright as those at eye level. */
export function wallLight(route:string,top:number):[number,number][]{
  return /^K[56]/.test(route)?[[-.36,.3],[.86,.8],[1.36,1.12],[2.7,1.4],[top,.8]]:[[-.36,.19],[.86,.52],[1.36,.83],[2.7,1.19],[top,.53]]
}
/** Physical length of one texture repeat, in metres. */
export const finishPitch={paving:1.6,'wall-square':.8,'wall-mosaic':.4,'wall-hex':.42,'wall-brick':.4,'wall-course':.4,'wall-upright':.4,'wall-wide':.6,'wall-clay':1.2,'wall-herringbone':.374,'wall-panel':1.2,'wall-sheet':1.44,'wall-ribbed':.48,'wall-marble':2.4,'wall-granite':1.6,'wall-speckle':1.2,'wall-board':.9,'ceiling-panel':1.2,'ceiling-board':1.2,'ceiling-boss':.75} as const

/** Moulded plastic seats fixed to a ledge along the wall. Photographs of
 * Muakjae, Apgujeong, Sinsa, Yangjae and Ichon with the screen doors in place.
 * The wall is on the s side of x. */
export function bucketSeats(b:Batch,d:number,x:number,s:number,f:number,seats:readonly string[],ledge='#cfccc2',top?:string){
  const pitch=.56,length=seats.length*pitch,wall=x+s*.5
  b.box('base',d,wall-s*.25,f+.17,.5,.34,length+.16,parseInt(ledge.slice(1),16))
  b.box('rubber',d,wall-s*.25,f+.05,.51,.1,length+.17,0x25282b)
  if(top)b.box('base',d,wall-s*.25,f+.345,.54,.05,length+.2,parseInt(top.slice(1),16))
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

/** Timber slab in a brushed steel frame with looped ends, along the walls
 * of the Byeollae extension. Two thin bars divide the seat. */
export function loopBench(b:Batch,d:number,x:number,f:number,wood=0x9a5a35){
  b.box('paint',d,x,f+.43,.44,.045,1.72,wood)
  for(const o of [-1,1]){
    for(const q of [-.2,.2])b.box('steel',d+o*.9,x+q,f+.29,.05,.58,.03,0xb4b7b7)
    b.box('steel',d+o*.9,x,f+.58,.45,.03,.05,0xb4b7b7)
    b.box('steel',d+o*.9,x,f+.02,.45,.03,.05,0xb4b7b7)
    b.box('steel',d+o*.29,x,f+.5,.4,.018,.018,0xb4b7b7)
    b.box('steel',d,x+o*.16,f+.395,.04,.03,1.78,0xa3a6a6)
  }
  b.face('shadow',d,x,f+.03,1.3,3,0,0xffffff,-HALF)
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

/** rim is the tinted edge of the glass in Lines 7 and 8. The grey heads of
 * the later screens are plain and carry the names in white. */
type DoorFinish={head:number,frame:number,glass:number,rim?:number,plain?:boolean,
  /** Height of the coloured strip under the head, where it is broad. */
  strip?:number
  /** Warning bar across every pane. */
  bar?:number}
const pale:DoorFinish={head:0xf1f2f1,frame:0xc6cac8,glass:0x7da7a5}
const dark:DoorFinish={head:0xf1f2f1,frame:0x4b4d50,glass:0x8b9698}
const white:DoorFinish={head:0xf0f1ee,frame:0xe4e5e1,glass:0x6f7d7c}
// Ui-Sinseol Line: charcoal head over a lime strip, white frames and a red
// bar on smoked glass at all thirteen stations.
const lime:DoorFinish={head:0x4a5156,frame:0xe0e2e1,glass:0x6d787c,strip:.105,bar:0xb23a40}
// Gyeongui Line below ground: satin grey head and posts, smoked glass
// (205, 5245, 4887, 5263).
const smoked:DoorFinish={head:0xa9aaad,frame:0x8b8d90,glass:0x5f686a}
const grey:DoorFinish={head:0x8d9397,frame:0x9fb0ae,glass:0x7da7a5}
/** Byeollae extension: warm grey frames around dark glass. */
const taupe:DoorFinish={head:0xe4e0da,frame:0xb3aaa2,glass:0x5d666b}
/** Namwirye opened later with cream screens. */
const cream:DoorFinish={head:0xe6e2d9,frame:0xe6e2d9,glass:0x7da7a5}
const tinted:DoorFinish={...pale,rim:0x6f9c9a}
const slate:DoorFinish={...grey,rim:0x6f9c9a,plain:true}
/** Full-height screens differ by installer. Lines 3 and 4 have black
 * frames, 5 and 7 pale ones, 8 a grey head with the names in white. Bare metal
 * encloses the slate strip of Line 6 and eastern Line 5. Sinnae opened in 2019 with
 * dark frames and a dark head. */
export function doorFinish(route:string,id:string):DoorFinish|undefined{
  // White heads on Line 1. Frames are bare metal at Jongno 3-ga (#26214),
  // City Hall (#24852) and Seoul (#25566), dark at the other stops.
  if(/^K1/.test(route))return ['130','132','133'].includes(id)?{...dark,frame:0xb4b8b8}:dark
  // Euljiro 3-ga was refitted with dark grey screens by 2022.
  if(route==='K3'&&id==='330')return {head:0x6b7274,frame:0x43464a,glass:0x8b9698}
  // Jongno 3-ga, photographs of 2023: light aluminium frames.
  if(route==='K3'&&id==='329')return {...dark,frame:0xc9c8c2}
  // Yangjae has cream frames and Dogok grey ones, both with dark glass.
  if(route==='K3'&&id==='342')return {...dark,frame:0xc4bca9}
  if(route==='K3'&&id==='344')return {...dark,frame:0x8d9092}
  if(/^K[34]/.test(route))return dark
  if(route==='Kl')return lime
  if(route==='Kc')return smoked
  // Gangnam-gu Office and Hak-dong still have white heads, Nonhyeon and the
  // stations beyond it grey ones.
  if(route==='K7')return Number(id)<732?tinted:slate
  // Bare metal encloses the slate strip of Line 6 and eastern Line 5.
  const panes=doorPanes(route,id)
  if(panes){
    const {rim,frame=pale.frame,glass=pale.glass,bar}=panes
    return {...pale,rim,frame,glass,bar,...doorHead(route,id)?.band!==undefined&&{head:0xc3c7ca}}
  }
  if(route==='Kn')return white
  if(route==='K8'&&id==='821')return cream
  if(route==='K8'&&Number(id)>=810)return slate
  if(route==='K8')return taupe
  if(route==='K6'&&id==='648')return {head:0x747a75,frame:0x45484a,glass:0x8b9698}
  if(route==='K6')return pale
  // Sindorim: white frames on the loop, black ones on the branch.
  if(/^K2/.test(route)&&id==='234')return route==='K2D'?dark:white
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
 * docs/seoul-underground-platforms.md. Sizes are read off the doors. A 'line'
 * keeps the strip yellow and only adds the arrows. */
export function doorwayMarks(b:Batch,positions:number[],edge:number,s:number,f:number,width:number,y:number,pads:boolean|'single'|'line'|'arrows'=false,screens=true,tone:number|T.Color=tactileTint,patch=false,studs=0xb9626b){
  const line=pads==='line'||pads==='arrows'
  if(line)pads=false
  const ui=b.course?.line.code==='Kl'
  const near=edge+s*(pads?.45:.488),far=edge+s*(pads==='single'?.754:pads?1.05:.792),h=f+.018,half=width/2+(pads?.2:0)
  positions.forEach((d,i)=>{
    if(patch)b.sweep('bumps',d-.62,d+.62,[[far+s*.004,h],[far+s*.304,h]],tone,.3)
    if(!line)b.sweep(pads?'bumps':'door-studs',d-half,d+half,[[near,h],[far,h]],pads?tone:studs,pads?.3:.304,2)
    // Broad end on one edge of the studs, point towards the other.
    const arrow=(at:number,base:number,tip:number,span:number,color:number)=>{
      const p=(v:number,x:number)=>b.coord(at+v,x,h+.003)
      b.quad('base',p(-span,base),p(-.004,tip),p(.004,tip),p(span,base),color)
    }
    // Ui-Sinseol: on the stone between the studs and the doors (#40451, #40145).
    if(ui){
      for(const o of [-1,1])arrow(d+o*(half-.14),near-s*.01,near-s*.13,.17,0x26282b)
      arrow(d,near-s*.17,near-s*.05,.13,0x26282b)
      return
    }
    for(const o of [-1,1])arrow(d+o*(half-.14),far,far-s*.21,.13,0x3a383b)
    arrow(d,near,near+s*.21,.13,0x3a383b)
    if(pads||!screens||i%4!==1||i+1>=positions.length)return
    const at=(d+positions[i+1])/2,x=edge+s*.66,top=Math.min(f+3.02,y-.4)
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

/** Ribbed slabs run from the studs of one door across the platform, turn at a
 * studded plate and end at the stairs. Only the door just ahead of the stairs
 * has them. Which door it is on site is an estimate (docs/seoul-station-survey.md). */
export function guideWay(b:Batch,doors:readonly number[],from:number,x:number,to:number,f:number,tone:number|T.Color=tactileTint){
  const door=Math.max(...doors.filter(d=>d<to-.5)),side=Math.sign(x-from),h=f+.018
  if(!Number.isFinite(door)||Math.abs(x-from)<.4)return
  const turn=x-side*.15
  b.quad('ribs',b.coord(door-.15,from,h),b.coord(door+.15,from,h),b.coord(door+.15,turn,h),b.coord(door-.15,turn,h),tone,.3)
  b.sweep('bumps',door-.15,door+.15,[[x-.15,h],[x+.15,h]],tone,.3)
  b.sweep('ribs',door+.15,to,[[x-.15,h],[x+.15,h]],tone,.3)
  return door
}

// Halls of Incheon Line 1 whose photographs show the lamps in the floor. The
// others are photographed too dimly to tell (docs/seoul-elevated-platforms.md).
const mirrored=new Set(['I107','I108','I109','I112','I115','I116','I117','I121','I124','I125','I126','I129','I132','I133','I135','I136','I137','I138'])
/** Stone laid on the platforms of a station. Guseong has matt slate. */
export function floorFinish(route:string,id:string,outdoor:boolean){
  // Every EverLine hall is roofed. Its dark granite is polished, and so are the
  // decks of Incheon Line 2 (#19365, #19363) except at Incheon Grand Park.
  if(route==='Kk'||route==='Kb'&&id!=='I226'||route==='Ka'&&id==='I110')return 'paving-gloss'
  if(outdoor)return openPaving(route,id)
  // Kkachiul to Bupyeong-gu Office (#18790, #18791, #5701, #25410). Sangok and
  // Seongnam, opened later, have the same stone without the polish.
  if(route==='K7'&&id>='751'&&id<='759')return 'paving-gloss'
  // Ui-Sinseol lays polished speckled granite, which mirrors its lamps.
  // So does the pale granite of the Gimpo Goldline (#30567, #6715, #30585).
  return (/^K[dghlm]$/.test(route)||route==='Ka'&&mirrored.has(id)||route==='Ki'&&id>'S15'||route.startsWith('Ko')&&id!=='X110')?'paving-gloss':'paving'
}
