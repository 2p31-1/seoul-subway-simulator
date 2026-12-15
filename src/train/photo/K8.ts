import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {alloy,chrome,enamel,glyph,ink,led,light,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V} from '../geometry.ts'
import {placard} from '../printing.ts'

// Hanjin 816–820, second batch. Proportions estimated against the 3.12 m shell.
// Front, emergency door, white pinstripe and skirt: https://2427junction.com/1802koreaseoul.jpg
// Side at Bokjeong: https://2427junction.com/1805koreaseoul.jpg
// Modern operator plate and paired optics on a related first-batch cab:
// https://images.k-wiki.kr/0/05/서교공_8호선_1차분.JPG
const pink=0xcd205b,ivory=0xf7f3ed,seal=0x12171c,metal=0xc5c6c4
const bands=[[.265,.408,pink],[.408,.443,ivory],[.443,.586,pink]] as const

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const sheet=sideAt(x+Math.sign(x)*.004)
  for(const [lo,hi,color] of bands)m.sheet(paint,color,sheet,z0,f.floor+lo,z1,f.floor+hi)
}

type Shell=(depth?:number)=>Surface

// The clear white reflector is inboard of the smaller red tail marker.
function lamps(m:CoachMesh,S:Shell,y:number,rear:boolean){
  for(const d of sides){
    const x=d*.908
    m.round(rubber,seal,S(.026),x,y,.565,.304,.057,4)
    m.ring(alloy,0x929796,S(.029),x,y,.548,.289,.047,.017,S(.068))
    m.ring(chrome,0xd3d8d6,S(.068),x,y,.514,.255,.031,.019,S(.07))
    m.round(trim,0x292a28,S(.061),x,y,.478,.22,.023,3)
    for(const inner of [true,false]){
      const cx=x+d*(inner?-.108:.108),on=inner!==rear
      const color=inner?(on?0xffedbd:0x667175):(on?0xff251e:0x411217)
      m.ring(trim,inner?0xabb4b1:0x121718,S(.065),cx,y,.205,.157,.035,.016,S(.069))
      m.round(on?(inner?light:led):enamel,color,S(.068),cx,y,.174,.126,.02,4)
      if(!m.distant){
        for(let i=-3;i<=3;i++){
          const u=cx+i*.021
          m.sheet(enamel,inner?0xafaca2:0x661117,S(.071),u-.0015,y-.05,u+.0015,y+.05)
        }
        m.round(on?led:trim,on?color:0x31363a,S(.074),cx,y,.061,.044,.022,3)
      }
    }
    if(m.detailed)for(const side of sides){
      const k=y+side*.15
      m.sheet(trim,0x63676b,S(.04),x-.133,k-.012,x+.133,k+.012)
      for(const u of [-.107,.107])m.rod(chrome,metal,S(.039)(x+u,k),S(.046)(x+u,k),.007,6)
    }
  }
}

// The common drawhead occupies the middle recess. The skirt folds back on
// either side of it, with two downward sockets and a return behind the lip.
function apron(m:CoachMesh,f:TrainSpec){
  const z=-f.length/2,b=f.floor-.225
  const slope=(x:number,y:number):V=>[x,y,z+.15+.046*x*x+.086*(b-y)]
  const low=.19
  const silver=0xdadbd8
  m.sheet(enamel,silver,slope,-.55,low,.55,.443)
  m.sheet(trim,0x282c30,slope,-.55,.443,.55,.471)
  for(const d of sides){
    const row=(y:number,l:number,r:number):V[]=>[
      slope(d*l,y),slope(d*r,y),[d*(r+.065),y,z+.371+.08*(b-y)],[d*(r+.113),y,z+.78]]
    const bottom=row(low,.55,1.26),lip=row(.443,.55,1.282)
    const corner=row(.478,.593,1.287),top=row(b,.714,1.334)
    m.loft(enamel,silver,bottom,lip)
    m.loft(enamel,silver,lip,corner)
    m.loft(enamel,silver,corner,top)
    const edge=[lip[0],corner[0],top[0]]
    m.loft(trim,0x43464a,edge,edge.map(([x,y,v])=>[x,y,v+.105]))
    const x=d*.956
    const face:Surface=(u,v)=>{const [a,h,q]=slope(u,v);return [a,h,q-.009]}
    m.round(rubber,0x0c1016,face,x,b-.109,.203,.215,.018,3)
    m.rod(trim,0x393e42,face(x,b-.119),[x,b-.119,z+.159],.058,8,.048)
    m.rod(rubber,0x111519,[x,b-.119,z+.16],[x,b-.119,z+.148],.029,8)
    if(!m.distant){
      m.box(trim,0x54585d,[d*.451,.792,z+.168],[.158,.217,.117])
      m.tube(rubber,0x24272a,[[d*.412,.82,z+.082],[d*.411,.639,z+.051],
        [d*.376,.573,z+.033],[d*.263,.562,z+.015],[d*.206,.653,z+.001]],.021,7)
      m.box(alloy,0x989b96,[d*.451,.77,z+.101],[.084,.109,.028])
      m.rod(rubber,seal,[d*.451,.77,z+.099],[d*.451,.77,z+.079],.031)
    }
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,b=f.floor,base=b-.225,sill=b+.944
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.pow(Math.max(0,1-(x/h)**2),.29)
  const upper=(x:number)=>cap(x)-.106-.041*(x/h)**8
  const edge=(x:number,y:number)=>{
    const corner=Math.max(0,(Math.abs(x)-h+.263)/.263)
    return -f.length/2+.116+.069*(x/h)**2+.226*(1-Math.sqrt(Math.max(0,1-corner*corner)))+.024*((y-b)/2.6)**2
  }
  const S:Shell=(depth=0)=>(x,y)=>[x,y,edge(x,y)-depth]
  type Limit=number|((x:number)=>number)
  const panel=(finish:Finish,color:number,l:number,r:number,lo:Limit,hi:Limit,depth=0,n=24)=>{
    const p=S(depth)
    m.patch(finish,color,(u,v)=>{
      const x=mix(l,r,u)
      return p(x,mix(typeof lo==='number'?lo:lo(x),typeof hi==='number'?hi:hi(x),v))
    },m.distant?Math.ceil(n/2):n,2)
  }
  // Rolled roof edge and quarter returns share the shell's roof profile.
  const ribs=m.detailed?32:14
  m.patch(alloy,metal,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI)
    return S()(x,mix(upper(x)-.008,cap(x),v))
  },ribs,2)
  m.patch(alloy,metal,(u,v)=>{
    const x=h*Math.sin(Math.PI*(u-.5)),y=cap(x)
    return [x,y,mix(edge(x,y),g.front,v)]
  },ribs,2)
  panel(alloy,metal,-h,h,b-.063,sill,0,52)
  panel(rubber,0x343637,-h,h,b-.077,b-.063,0,42)
  panel(alloy,0xbabdbd,-h,h,base,b-.077,0,48)
  for(const d of sides){
    const side:Surface=(z,y)=>[d*h,y,z]
    m.patch(alloy,metal,(u,v)=>{
      const y=mix(base,g.eave,v)
      return side(mix(edge(h,y),g.front,u),y)
    },1,4)
    for(const [lo,hi,c] of bands)m.sheet(paint,c,sideAt(d*(h+.004)),edge(h,b+lo)-.006,b+lo,g.front,b+hi)
    panel(alloy,metal,d*(h-.044),d*h,sill,upper,0,6)
  }
  // Three separate apertures. A wide driver's pane, a narrow escape-door
  // pane and a wrapped corner light sit in the second batch's black reveal.
  const split=-.635,post=-1.237
  for(const [l,r,n] of [[-h+.044,post,10],[post,split,12],[split,h-.044,36]]){
    const a=l+.027,z=r-.027
    panel(rubber,seal,l,a,sill,upper,0,3)
    panel(rubber,seal,z,r,sill,upper,0,3)
    panel(rubber,seal,a,z,sill,sill+.032,0,n)
    const head=(x:number)=>upper(x)-.03
    panel(rubber,seal,a,z,head,upper,0,n)
    panel(pane,0x263747,a,z,sill+.032,head,0,n)
  }
  panel(rubber,0x181c22,split+.029,h-.138,x=>upper(x)-.322,x=>upper(x)-.038,-.021,30)
  // Header signs follow the bowed glass. Face the atlas towards -Z.
  const print=(rect:Rect,x:number,y:number,w:number,height:number,depth:number,style:Finish=ink)=>{
    const p=S(depth),[u,v,du,dv]=rect,n=6
    for(let i=0;i<n;i++){
      const l=x+w*(.5-i/n),r=l-w/n
      m.card(style,[u+du*i/n,v,du/n,dv],p(l,y+height/2),p(r,y+height/2),p(r,y-height/2),p(l,y-height/2))
    }
  }
  print(placard.destination,.016,f.height-.285,.818,.192,.009)
  print(placard.service,.923,f.height-.326,.443,.181,.009)
  print(placard.operator,.02,b+.75,.464,.152,.01)
  print(rear?placard.tailNumber:placard.number,.926,b+.093,rear?.658:.444,.141,.011,glyph)
  const ribbon=S(.008)
  for(const [lo,hi,c] of bands){
    panel(paint,c,.594,h,b+lo,b+hi,.008,25)
    m.patch(paint,c,(u,v)=>{
      const level=mix(lo,hi,v)
      const corner=Math.max(0,Math.abs(level-.4255)-.1065)
      return ribbon(mix(.594-Math.sqrt(Math.max(0,.054**2-corner**2)),.594,u),b+level)
    },1,8)
    panel(paint,c,-h,split,b+lo,b+hi,.008,25)
    m.patch(paint,c,(u,v)=>{
      const level=mix(lo,hi,v),along=(level-bands[0][0])/(bands[2][1]-bands[0][0])
      const x=mix(-.189+.776*along,split,u)
      return ribbon(x,b+mix(-.058,level,u*(2-u)))
    },20,2)
  }
  for(const x of [post,split])panel(rubber,seal,x-.005,x+.005,b-.065,sill,.013,1)
  lamps(m,S,b+.4255,rear)
  // Low parked arm stays below the horizontal sightline from the desk.
  const pivot=S(.067)(.744,sill-.101)
  m.rod(rubber,seal,S(.001)(.744,sill-.101),pivot,.033,9,.026)
  m.tube(trim,0x191e23,[pivot,S(.078)(.374,sill+.092),S(.071)(.15,sill+.136)],.011,6)
  m.tube(rubber,0x11151a,[S(.043)(-.12,sill+.102),S(.043)(.15,sill+.136),S(.043)(.52,sill+.154)],.013,6)
  if(!m.distant){
    m.tube(trim,0x23282d,[S(.054)(-.054,sill+.111),S(.074)(.15,sill+.136),S(.057)(.437,sill+.152)],.007,6)
    m.rod(chrome,0x828381,pivot,S(.075)(.744,sill-.101),.012,6)
  }
  apron(m,f)
}
