// Dimensions estimated by scaling the 3.12 m body width in photos and video.
// Rotem 217 at Gangbyeon (0:33–0:50), 258 at Seongsu (0:08) and Sindap (0:04).
// https://www.youtube.com/watch?v=Vn5fVbuJe6c&t=33s
// https://www.youtube.com/watch?v=N1ENLCuaky0&t=8s
// https://www.youtube.com/watch?v=aWwbpMy0TUM&t=4s
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_2_train_arriving_at_Guro_Digital_Complex_(2-68).jpg
// https://commons.wikimedia.org/wiki/File:Seoul-metro-2022-20180916-102152.jpg
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_2000_(2nd-gen),_Line_2,_Gangbyeon_(20250817)_(54776424027).jpg
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_2000_(2nd-gen),_Line_2,_Sindaebang_(20240406)_(54219626122).jpg
import {rearNumber,type TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {placard,type StopLabel} from '../printing.ts'
import {atlasHeight} from '../carriage-map.ts'
import {
  type Finish,type Rect,type Surface,type V,CoachMesh,
  alloy,chrome,clamp,desk,gel,glyph,ink,led,light,lining,mix,paint,pane,rubber,sideAt,sides,trim
} from '../geometry.ts'

const mint=0x6adeae,black=0x242830,metal=0xc3bfba,seal=0x111216
// Dawonsys 245, fifth batch. 2045 in the cover photo and on the test track
// (0:29), 2545 at Guro Digital Complex (0:02), tail at Yangcheon-gu Office (0:35).
// https://www.youtube.com/watch?v=3KAiH97TAZo
// https://www.youtube.com/watch?v=RmKLRV2E2ng&t=29s
// https://www.youtube.com/watch?v=alKuq-VAhQY&t=2s
// https://www.youtube.com/watch?v=JtqHlg_QkOE&t=35s
const post=0x40464d,green=0x0ca467
const waist=.506,bandHeight=.221
// A static operator plaque fits in the service slot. The red LED combines
// the train number and destination on a single board.
const logo:Rect=[770/2048,2/atlasHeight,252/2048,124/atlasHeight]
const newer=(f:TrainSpec)=>f.count===6

export function decals(c:CanvasRenderingContext2D,f:TrainSpec,destination:string,service:string,code=f.code,stops:readonly StopLabel[]=[]){
  const refresh=newer(f)
  function draw(rect:Rect,bg:string,paint:()=>void){
    const [x,y,w,h]=rect
    c.save()
    c.translate(x*2048,y*atlasHeight)
    c.fillStyle=bg;c.fillRect(-2,-2,w*2048+4,h*atlasHeight+4)
    c.scale(w*2048/768,h*atlasHeight/192)
    c.beginPath();c.rect(0,0,768,192);c.clip()
    c.textBaseline='middle';c.textAlign='center'
    paint()
    c.restore()
  }
  function text(msg:string,x:number,y:number,px:number,colour:string,max:number){
    c.fillStyle=colour;c.font='700 '+px+'px "Noto Sans KR", "Apple SD Gothic Neo", sans-serif'
    c.fillText(msg,x,y,max)
  }
  // Use the direction of the actual traversal, including the 243 → 201 wrap.
  let title=destination
  if(code==='K2'&&f.count===10&&stops.length>1&&(!destination||destination===stops[0].name||destination==='순환')){
    const difference=Number(stops[1].code)-Number(stops[0].code)
    if(Math.abs(difference)===1||Math.abs(difference)===42)title=difference===1||difference===-42?'내선순환':'외선순환'
  }
  const train=service.match(/\d{3,4}/)?.[0]
  const digits=train&&train!==f.number?train.padStart(4,'0'):''
  draw(placard.destination,'#141b20',()=>{
    const red=refresh?'#ff4735':'#ff513b'
    text(title,digits?241:384,98,refresh?153:132,red,digits?447:710)
    if(digits)text(digits,622,98,refresh?139:119,red,265)
    c.fillStyle='#13161d72'
    for(let v=0;v<192;v+=8)c.fillRect(0,v,768,1.65)
    for(let u=0;u<768;u+=6)c.fillRect(u,0,1.1,192)
  })
  for(const rear of [false,true]){
    const num=rear?rearNumber(f):f.number
    draw(rear?placard.tailNumber:placard.number,refresh?'#0ca467':'#52c99b',()=>{
      c.save();c.scale(1.8,1)
      text(num,384/1.8,98,163,'#f5f6f3',399)
      c.restore()
    })
  }
  draw(logo,'#24262a',()=>{
    c.save();c.translate(384,50);c.scale(1.1,.56)
    c.fillStyle='#19479c';c.beginPath();c.arc(0,0,78,0,Math.PI*2);c.fill()
    c.transform(1,0,-.35,1,0,0)
    c.strokeStyle='#fff';c.lineWidth=21
    c.beginPath();c.moveTo(66,-44);c.lineTo(-20,-44);c.bezierCurveTo(-59,-44,-59,0,-20,0)
    c.lineTo(20,0);c.bezierCurveTo(59,0,59,44,20,44);c.lineTo(-66,44);c.stroke()
    c.restore()
    if(refresh)return
    c.save();c.scale(1.72,1)
    text('서울교통공사',384/1.72,146,80,'#ffdc62',414)
    c.restore()
  })
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,cab=false){
  const d=Math.sign(x),side=sideAt(x+d*.004)
  const modern=newer(f),leaf=Math.abs(x)<f.width/2-.01
  const b=f.floor,high=f.height-.505,first=f.doors[0]-f.doorWidth/2
  const crew=cab&&!leaf&&z1<first-.001
  if(modern&&leaf){
    // The stainless door leaves contrast with the white panels. Keep the
    // existing .50 × .946 m glazed opening clear as the leaf slides.
    const S=sideAt(x+d*.002)
    m.sheet(alloy,0x898783,S,z0,b+.014,z1,b+.777)
    m.sheet(alloy,0x898783,S,z0,b+1.723,z1,b+1.866)
    m.sheet(alloy,0x898783,S,z0,b+.777,z0+.062,b+1.723)
    m.sheet(alloy,0x898783,S,z1-.062,b+.777,z1,b+1.723)
  }
  if(!modern&&crew)return
  const nose=cab&&!leaf&&Math.abs(z1-first)<.001
  const band=(y:number,h:number,color:number)=>m.sheet(paint,color,side,z0,b+y,z1,b+y+h)
  if(modern)band(waist,bandHeight,green)
  else if(!nose){
    band(.45,.207,mint)
    band(.704,.036,0x238765)
    if(m.detailed&&!leaf)for(const h of [.405,.687])m.sheet(trim,0x929491,side,z0,b+h,z1,b+h+.009)
  }
  if(leaf||crew)return
  // Only fixed bays supply the upper stripe, including the adjacent lintel.
  const end=f.doors.some(z=>Math.abs(z-f.doorWidth/2-z1)<.001)?z1+f.doorWidth:z1
  let start=z0
  if(!modern&&nose){
    // The Rotem return curves around the first passenger doorway. The shared
    // body has a shorter pocket between this doorway and the crew door.
    const edge=z0-.074
    start=z1+.13
    m.patch(paint,mint,(u,v)=>{
      const z=mix(edge,edge+.059,v),y=b+mix(.45,.657,v),r=z1-z
      const t=u*Math.PI/2
      return side(z1-r*Math.sin(t),y+(.742+b-y)*(1-Math.cos(t)))
    },10,1)
    m.patch(paint,0x238765,(u,v)=>{
      const t=u*Math.PI/2
      return side(z1-(.139-.035*v)*Math.sin(t),b+.858-(.154-.036*v)*Math.cos(t))
    },8,1)
    m.patch(paint,mint,(u,v)=>{
      const dz=.059*v
      return side(edge+dz+(.135-dz)*u*u+.06*v*u,mix(b+.742,high-.207,u))
    },12,1)
    m.patch(paint,mint,(u,v)=>{
      const t=u*Math.PI/2
      return side(start-(start-edge-.135-.06*v)*Math.cos(t),high-.207+(.279-.072*v)*Math.sin(t))
    },8,1)
  }
  m.sheet(paint,modern?green:mint,side,start,high,end,high+.072)
}

type Edge=number|((x:number)=>number)
type Plane=(offset:number)=>Surface

// A segmented decal follows the bow of the front across its full width.
// The driver looks toward -Z, hence the reversed X order seen from the track.
function sign(m:CoachMesh,layer:Plane,rect:Rect,x:number,y:number,w:number,h:number,d:number,mat:Finish){
  const front=layer(d),n=m.detailed?10:5
  const [u,v,du,dv]=rect
  for(let i=0;i<n;i++){
    const a=x+w*(.5-i/n),b=a-w/n
    m.card(mat,[u+du*i/n,v,du/n,dv],front(a,y+h/2),front(b,y+h/2),front(b,y-h/2),front(a,y-h/2))
  }
}

function skirt(m:CoachMesh,layer:Plane,z:number,modern:boolean){
  const face=layer(0),cut=modern?1.018:.585
  // The 245 skirt wraps around the side buffers. The Rotem sets have
  // separate auxiliary light pockets in the skirt.
  m.housing(trim,0x151719,[0,.748,z+.415],[cut*2+.06,.506,.208],.058)
  for(const d of sides){
    const rows=modern?16:6
    const shape=(u:number,v:number):V=>{
      const toe=1-v
      const notch=modern?.154*Math.sqrt(Math.max(0,1-((v-.508)/.231)**2)):0
      const edge=cut+.043*Math.exp(-v*16)-.067*Math.pow(v,12)+notch
      const x=d*mix(edge,1.558-.042*toe,u)
      const y=mix(.452+.225*u**8,1.032,v)
      const p=face(x,y)
      return [x,y,p[2]+.093*toe**3]
    }
    m.patch(modern?paint:alloy,modern?0xeeeeef:metal,shape,14,rows)
    const arc=(u:number)=>shape(u,0)
    const lip=Array.from({length:15},(_,i)=>arc(i/14))
    m.loft(trim,0x404044,lip,lip.map(([x,y,t])=>[x,y+.015,t+.25]))
    const jamb=Array.from({length:rows+1},(_,i)=>shape(0,i/rows))
    m.loft(trim,0x252528,jamb,jamb.map(([x,y,t])=>[x,y,t+.197]))
    const edge=Array.from({length:7},(_,i)=>shape(1,i/6))
    m.loft(alloy,metal,edge,edge.map(([x,y])=>[x,y,z+.79]))
    const rim=Array.from({length:17},(_,i)=>shape(i/16,1))
    m.tube(trim,0x423f41,rim,.005,5)
    if(modern){
      m.rod(rubber,seal,[d*1.023,.743,z+.32],[d*1.023,.743,z+.118],.123,14)
      m.rod(trim,0x333539,[d*1.023,.743,z+.12],[d*1.023,.743,z+.109],.081,14)
    }else{
      const pocket=(depth:number):Surface=>(u,v)=>{
        const [x,y,k]=layer(depth)(d*.934+u,.837+v)
        return [x,y,k+.093*((1.032-y)/.58)**3]
      }
      m.round(rubber,seal,pocket(.01),0,.039,.183,.244,.082)
      const p=(depth:number)=>pocket(depth)(0,0)
      m.rod(trim,0x4f4c49,p(.009),p(.026),.056,12,.051)
      m.rod(gel,0x918772,p(.026),p(.033),.038,10)
    }
    const stop=d*(modern?.817:.703)
    m.housing(rubber,seal,[stop,.893,z+.12],[.225,.186,.17],.025)
    for(let i=0;i<4;i++)m.box(trim,0x555658,[stop,.828+i*.044,z+.033],[.214,.015,.023])
    if(!m.detailed)continue
    m.housing(trim,0x464545,[d*.468,.767,z+.258],[.124,.229,.119],.033)
    m.housing(rubber,seal,[d*.468,.767,z+.197],[.079,.157,.033],.025)
    m.tube(rubber,0x252326,[[d*.15,.786,z+.045],[d*.298,.64,z+.102],[d*.451,.577,z+.19],[d*.49,.681,z+.31]],.02)
  }
  m.housing(trim,0x28292a,[0,.796,z+.058],[.431,.332,.476],.037)
  m.housing(trim,0x858586,[0,.543,z-.059],[.338,.152,.201],.023)
  for(const d of sides)m.fill(paint,0xe8b833,(x,y)=>[d*.079+x,.536+y,z-.161],[[0,.024],[-.02,-.018],[.02,-.018]])
  if(modern){
    m.box(alloy,0x8d8f90,[0,.828,z-.18],[.31,.241,.092])
    m.rod(trim,0x424248,[.046,.829,z-.211],[-.075,.789,z-.357],.068,9,.051)
    m.housing(rubber,seal,[.087,.844,z-.241],[.105,.171,.036],.018)
    return
  }
  // A fitted, folded canvas cover is visible in the Gangbyeon photograph.
  const fold:V[]=[[.22,.963,z-.151],[.115,.951,z-.218],[-.178,.962,z-.18],[-.23,.74,z-.19],[-.186,.659,z-.187],[.03,.621,z-.225],[.211,.657,z-.202],[.216,.784,z-.174]]
  m.loft(rubber,0x222224,fold,fold.map(([x,y])=>[x,y,z+.127]),true)
  const knot:V=[-.025,.787,z-.239]
  for(let i=0;i<fold.length;i++)m.quad(rubber,[0x303034,0x202022,0x28292b][i%3],fold[i],fold[(i+1)%fold.length],knot,knot)
}

// On the fifth batch the white clusters are outboard and the red ones
// inboard, reversed relative to the older Rotem sets.
function lamps(m:CoachMesh,layer:Plane,rear:boolean,modern:boolean){
  for(const d of sides){
    const plane=(depth:number):Surface=>(u,v)=>layer(depth)(d*((modern?.667:.94)+u+v*(modern?.578:.225)),(modern?1.728:1.514)+v)
    const width=modern?.648:.463,height=modern?.284:.212
    m.round(trim,0x3e4241,plane(.017),0,0,width+.025,height+.026,.019)
    m.round(rubber,0x070809,plane(.022),0,0,width,height,.015)
    const main=modern?.151:-.104,marker=modern?-.151:.114
    const lens=modern?.267:.19
    for(const x of [main,marker]){
      m.round(trim,0x515458,plane(.029),x,0,lens,height-.058,.009)
      m.round(gel,x===main?0x545c5f:modern?0x494241:0x3b1a1c,plane(.034),x,0,lens-.017,height-.075,.009)
    }
    const cols=m.detailed?5:3,rows=m.detailed?3:2
    const center=rear?marker:main
    for(let i=0;i<cols;i++)for(let j=0;j<rows;j++){
      const x=center+(i/(cols-1)-.5)*(modern?.189:.133),y=(j/(rows-1)-.5)*(modern?.119:.078)
      const p=(depth:number)=>plane(depth)(x,y)
      const size=m.detailed?(modern?.015:.012):.021
      if(modern&&m.detailed)m.round(gel,0x989896,plane(.038),x-2*center,y,.024,.018,.005,1)
      if(m.detailed)m.rod(chrome,0xc5bfb3,p(.032),p(.039),.016,7)
      m.rod(led,rear?0xfc1e0d:0xfff6dc,p(.038),p(.042),size,7)
    }
    if(m.detailed)m.rod(light,rear?0xc32514:0xfffaee,plane(.042)(center-.067,0),plane(.042)(center+.067,0),.0034,6)
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const modern=newer(f),h=g.half,z=-f.length/2,base=1.032
  const glassLo=modern?1.973:1.967,glassHi=modern?3.041:3.006
  const layer:Plane=(depth)=>(x,y)=>{
    const u=Math.abs(x)/h,r=clamp((u-.78)/.22)
    const bow=.105*u*u+.151*(1-Math.sqrt(1-r*r))
    const lean=(modern?.168:.28)*((y-base)/2.73)**2*(1-.62*r*r)
    return [x,y,z+.094+bow+lean-depth]
  }
  const front=layer(0),skin=modern?paint:alloy,colour=modern?f.body:metal
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const edge=(e:Edge,x:number)=>typeof e==='number'?e:e(x)
  function patch(mat:Finish,color:number,a:number,b:number,lo:Edge,hi:Edge,d=0,n=32,k=3){
    const S=layer(d)
    m.patch(mat,color,(u,v)=>{
      const x=mix(a,b,u)
      return S(x,mix(edge(lo,x),edge(hi,x),v))
    },m.detailed?n:Math.max(2,n>>1),k)
  }
  const outer=modern?1.319:1.395,w=modern?1.276:1.249
  const lowerCorner=1.161
  const bevel=(x:number)=>1.534+Math.max(0,Math.abs(x)-.894)*(glassLo-1.534)/(lowerCorner-.894)
  const sill=(x:number)=>modern?Math.max(glassLo,bevel(x)):glassLo
  for(const d of sides){
    patch(skin,colour,d*outer,d*h,base,cap,0,10,8)
    m.patch(skin,colour,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [d*h,y,mix(front(d*h,y)[2],g.front,u)]
    },1,6)
  }
  m.patch(skin,colour,(u,v)=>{
    const x=h*Math.sin(Math.PI*(u-.5)),y=cap(x)
    return [x,y,mix(front(x,y)[2],g.front,v)]
  },48,1)
  const S=layer(.012),head=(x:number)=>cap(x)-(modern?.296:.175)-.082*(x/w)**8
  const arc=(x:number,end:number,r:number)=>r-Math.sqrt(Math.max(0,r*r-Math.max(0,Math.abs(x)-end+r)**2))
  if(!modern){
    const lo=(x:number)=>1.124+arc(x,outer,.289)
    const darkLo=(x:number)=>1.318+arc(x,w,.123)
    patch(skin,colour,-outer,outer,base,lo,0,64)
    patch(paint,mint,-outer,outer,lo,glassLo,0,64)
    patch(paint,mint,-outer,outer,glassHi,cap,0,64)
    for(const d of sides)patch(paint,mint,w*d,outer*d,glassLo,glassHi,0,6)
    patch(paint,black,-w,w,darkLo,glassLo,.007,62)
    patch(paint,black,-w,w,glassHi,head,.007,62)
    // Off-centre emergency door on the left when viewed from track level.
    for(const x of [1.249,.661]){
      patch(rubber,seal,x-.005,x+.005,1.194,glassHi,.016,1,7)
    }
    patch(rubber,seal,.661,1.249,1.187,1.201,.016,12)
    m.tube(rubber,seal,[S(.661,glassHi),S(.676,glassHi+.079),S(.797,head(.797))],.008,6)
    m.round(gel,0x2556b7,layer(.016),0,1.71,.238,.216,.108)
    sign(m,layer,logo,0,1.595,1.065,.484,.019,glyph)
  }else{
    // 2045 has a broad grey lamp panel below the one-piece windscreen.
    // The green stripe dips around it and joins the waist stripe at the cab.
    patch(paint,colour,-outer,outer,base,sill,0,80)
    patch(paint,post,-outer,outer,glassHi,cap,0,44)
    for(const d of sides)patch(paint,post,w*d,outer*d,sill,glassHi,0,4)
    const dip=(x:number)=>{
      const u=clamp((Math.abs(x)-.962)/.551)
      return mix(1.116,f.floor+waist,u*u*(3-2*u))
    }
    patch(paint,post,-lowerCorner,lowerCorner,bevel,glassLo,.006,60)
    patch(paint,black,-w,w,glassHi,head,.007,48)
    patch(paint,green,-h,h,dip,x=>dip(x)+bandHeight,.011,80)
    for(const d of sides){
      const y=f.floor+waist
      m.patch(paint,green,(u,v)=>{
        const p=layer(.011)(d*h,y+v*bandHeight)
        return [d*(h+u*.004),p[1],mix(p[2],g.front,u)]
      },1,2)
    }
    m.round(chrome,0xc3c6ca,layer(.015),0,1.695,.276,.276,.138,8)
    m.round(gel,0x244eaa,layer(.016),0,1.695,.257,.257,.128,8)
    sign(m,layer,[logo[0]+logo[2]*.354,logo[1],logo[2]*.292,logo[3]*.55],0,1.695,.307,.29,.019,glyph)
  }

  // Genuine openings with a recessed glass shader, never an opaque texture
  // behind the driving position. The wide pane is on the driver's side.
  const sections=modern?[-w,w]:[-w,.661,w]
  for(let i=1;i<sections.length;i++){
    const a=sections[i-1],b=sections[i],l=a+.057,r=b-.053
    const low=(x:number)=>glassLo+.084+(modern?.173*clamp((Math.abs(x)-1.071)/.145):arc(x-l-(r-l)*.5,(r-l)*.5,.059))
    patch(trim,black,a,l,sill,glassHi,.008,2)
    patch(trim,black,r,b,sill,glassHi,.008,2)
    patch(trim,black,l,r,sill,low,.008,64)
    patch(trim,black,l,r,glassHi-.047,glassHi,.008)
    patch(pane,0x1f3440,l,r,low,glassHi-.047,.006,24,4)
    patch(rubber,seal,l,r,glassHi-.063,glassHi-.047,.013,18)
  }
  if(m.detailed){
    // A separate inner liner closes the seam to the roof and the backs of
    // the outer mint mask and destination box cannot show through in cab.
    const inside=layer(-.054)
    patch(lining,0xb5b6b1,-h,h,glassHi,cap,-.056,32,4)
    patch(desk,0x393b3e,-h,h,glassLo-.27,glassLo,-.054)
    for(const d of sides){
      patch(lining,0xc9c8bb,d*w,d*h,glassLo,glassHi,-.056,12)
      m.loft(rubber,seal,[front(d*w,glassLo),front(d*w,glassHi)],
        [inside(d*w,glassLo),inside(d*w,glassHi)])
      m.rod(trim,seal,inside(d*w,glassLo),inside(d*w,glassHi),.017,10)
    }
    patch(rubber,seal,-w,w,glassHi-.044,glassHi+.032,-.061,32)
    patch(desk,0x40454a,-w,w,glassHi+.032,glassHi+.115,-.065,32)
    for(const u of [-1.16,-.55,.55,1.16]){
      m.rod(chrome,metal,inside(u,glassHi+.07),layer(-.077)(u,glassHi+.07),.008,8)
    }
  }
  const displayY=modern?3.221:3.229
  m.patch(trim,0x373b42,(u,v)=>S((2*u-1)*mix(.765,.674,v),displayY+.316*(v-.5)),10,2)
  sign(m,layer,placard.destination,0,displayY,1.363,.263,.022,ink)
  sign(m,layer,rear?placard.tailNumber:placard.number,0,modern?1.116+bandHeight/2:1.224,modern?.536:.49,modern?.174:.145,.019,glyph)
  // A single wiper parks diagonally from its spindle under the main pane.
  const spindle=modern?.034:-.182,y=glassLo-.112
  m.rod(chrome,0xaaa8a1,S(spindle,y),layer(.045)(spindle,y),.026,10)
  const point=layer(.053)
  m.tube(trim,seal,[point(spindle,y),point(-.34,y+.079),point(-.69,glassLo+.225)],.013,7)
  m.tube(rubber,0x141418,[point(-.42,glassLo+.063),point(-.69,glassLo+.225),point(-.964,glassLo+.428)],.009,7)
  m.rod(chrome,0xbebfb9,S(.009,y),point(.009,y),.012,7)
  lamps(m,layer,rear,modern)
  skirt(m,layer,z,modern)
}
