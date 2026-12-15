// Original 9000 series, set 917. Dimensions below are estimates from the
// earlier Gaehwa cars, including the open escape hatch of 9001.
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_9_9000_series_9515_at_Gaehwa_Station.JPG
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_9_9000_series_9520_at_Gaehwa_Station.JPG
// https://commons.wikimedia.org/wiki/File:SeoulMetro9_Train_9502.JPG
// https://commons.wikimedia.org/wiki/File:Metro9_subway_front.JPG
import {alloy,chrome,clamp,desk,flatAt,glyph,ink,led,mix,paint,pane,rail,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Surface,type V} from '../geometry.ts'
import {placard} from '../printing.ts'
import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'

const black=0x11151a,silver=0xc4c8cc,gold=0xba904d
const satin:Finish=[.29,.35,.064,2]
const lacquer:Finish=[.28,.27,.052,1]
const carbon:Finish=[.24,.12,.032,1]

/** The band stops at the door jamb. Its alternating bars travel with each
 * leaf, including the recessed strip at the centre seal. */
export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const S=sideAt(x+Math.sign(x)*.004)
  const y=f.floor+.282,step=.077
  const door=Math.abs(x)<f.width/2-.018
  if(!door){
    m.sheet(lacquer,gold,S,z0,y,z1,y+5*step)
    return
  }
  const center=f.doors.find(z=>Math.abs((z0+z1)*.5-z)<f.doorWidth/2)
  if(center===undefined)return
  const d=(z0+z1)/2>center?1:-1,a=d>0?z0:z1,b=d>0?z1:z0
  for(let i=0;i<5;i++)m.sheet(lacquer,gold,S,a,y+i*step,i%2?b-.122*d:b,y+(i+1)*step)
}

type Face=(depth?:number)=>Surface

function badge(m:CoachMesh,S:Face,y:number){
  const point=(angle:number,r:number)=>S(.023)(r*Math.cos(angle),y+r*Math.sin(angle))
  const white=0xf8f8f3
  // Broken outer ring with the two swept tails of the 9.
  m.patch(paint,white,(u,v)=>point(mix(-1.23,4.139,u),mix(.094,.151,v)),32,1)
  const P=S(.024)
  m.round(paint,white,P,0,y,.079,.079,.039,5)
  for(const [a,b,width] of [[.011,-.049,.026],[.086,-.012,.037]]){
    m.patch(paint,white,(u,v)=>{
      const x=mix(a,b,u*(2-u))-width*u*v
      return P(x,y-.149+.149*u)
    },10,1)
  }
}

function lamps(m:CoachMesh,S:Face,rear:boolean,d:number){
  const x=d*1.025,y=3.245
  m.round(trim,0x333a40,S(.015),x,y,.263,.208,.029)
  m.ring(chrome,0xa9a9ab,S(.021),x,y,.205,.154,.023,.012)
  m.round(trim,0x232b34,S(.022),x,y,.181,.13,.016)
  const p=(z:number)=>S(z)(x,y)
  m.rod(chrome,0x8e9397,p(.025),p(.041),.066,14,.059)
  m.rod(rear?trim:led,rear?0x667480:0xffe8bd,p(.042),p(.048),.048,14)
  if(!rear)m.sticker(pane,[2,0,1,1],S(.065),x,y,.55,.55)
  const cx=.94*d,cy=1.596
  m.round(rubber,0x07080c,S(.015),cx,cy,.313,.118,.009)
  m.round(carbon,0x77101b,S(.024),cx,cy,.282,.087,.011)
  if(m.distant){
    if(rear)m.sheet(led,0xff1910,S(.03),cx-.115,cy-.03,cx+.115,cy+.03)
    return
  }
  for(let i=-7;i<=7;i++)for(let row=-1;row<=1;row++){
    const x=cx+i*.016,y=cy+row*.019
    m.sheet(rear?led:trim,rear?0xff240d:0xa5232c,S(.03),x-.006,y-.007,x+.006,y+.007)
  }
  if(rear)m.sticker(pane,[4,0,1,1],S(.039),cx,cy,.398,.253)
}

function apron(m:CoachMesh,g:CarSpace,z:number){
  const {half,front}=g
  const a=z+.018
  // The pilot is a continuous folded surround with a tapered opening,
  // leaving sight lines to the coupler carrier and the lower socket.
  for(const d of sides){
    const profile=(x:number,y:number,depth:number):V=>[x*d,y,a+depth]
    const outer:V[]=[[d*(half-.169),1.119,a+.095],[d*(half-.166),.974,a+.089],
      [d*(half-.169),.96,a+.101],[d*1.132,.443,a+.154],[d*1.077,.339,a+.164],[d*1.065,.319,a+.163],[d*.997,.19,a+.154]]
    const inner:V[]=[profile(.472,1.119,.011),profile(.569,.974,.005),profile(.57,.96,.018),
      profile(.506,.443,.069),profile(.478,.339,.081),profile(.432,.319,.081),profile(.432,.19,.069)]
    const bevel=outer.map(([x,y,k],i):V=>[x+d*(i<3?.145:.12),y,k+.083])
    const side=bevel.map(([,y]):V=>[d*(half-.01-.87*Math.max(0,.76-y)),y,front+.045+(1.119-y)*.56])
    m.loft(satin,0xc0c3c5,inner,outer)
    m.loft(satin,0xbcbec0,outer,bevel)
    const fold=bevel.map(([x,y,k],i):V=>[mix(x,side[i][0],.82),y,k+.013])
    m.loft(satin,0xbdc0c4,bevel,fold)
    m.loft(alloy,0xa4a6a7,fold,side)
    // Return the flange to the rounded cowl instead of leaving the outer
    // corners open above the pilot.
    m.quad(satin,silver,outer[0],bevel[0],[d*half,1.119,front],profile(half-.169,1.119,-.04))
    m.quad(satin,silver,[d*half,1.119,front],bevel[0],bevel[1],[d*half,.974,front])
    m.loft(trim,0x404349,inner,inner.map(([x,y])=>[x,y,front+.196]))
    m.quad(satin,0xc0c3c5,inner[5],inner[6],profile(0,.19,.069),profile(0,.319,.081))
    const sill=(k:number)=>profile(.958,.964,k)
    m.tube(rubber,0x44474b,[inner[1],sill(.033),outer[1],bevel[1],side[1]],.005)
    m.box(trim,0x4b525b,[d*.479,.749,a+.254],[.137,.196,.185])
    m.box(rubber,0x111719,[d*.479,.749,a+.157],[.062,.127,.017])
    m.box(trim,0x4f5357,[d*.345,.638,a+.218],[.419,.048,.114])
  }
  m.box(rubber,0x121519,[0,.693,front+.167],[1.19,1.004,.091])
  m.box(trim,0x242831,[0,.304,a+.26],[.944,.032,.361])
  m.box(trim,0x363a40,[0,.809,a+.141],[.263,.177,.513])
  m.housing(trim,0x484c50,[0,.827,a-.137],[.334,.255,.157],.024)
  const plate=flatAt(a-.22)
  m.ring(alloy,0xa1a39e,plate,0,.827,.346,.267,.019,.025)
  m.round(rubber,black,plate,0,.827,.295,.211,.011)
  m.rod(trim,0x8d8882,[.06,.827,a-.221],[.06,.818,a-.324],.084,9,.04)
  m.rod(trim,0x393d3e,[.06,.818,a-.324],[.06,.818,a-.327],.021,9)
  m.box(trim,0x646865,[-.093,.824,a-.239],[.085,.132,.046])
  m.housing(trim,0x62686e,[0,.53,a-.087],[.372,.179,.221],.019)
  for(const d of sides){
    const x=.085*d
    m.fill(paint,0xffcb23,flatAt(a-.201),[[x-.021,.506],[x+.021,.506],[x,.549]])
    if(!m.distant){
      m.box(trim,0x43494e,[d*.151,.644,a-.078],[.049,.074,.165])
      for(const y of [.468,.59,.721,.933])
        m.rod(chrome,0xa7a9a6,[d*.149,y,a-.196],[d*.149,y,a-.233],.012,6)
    }
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const {front,eave,half}=g
  const z=-f.length/2+.117
  const roof=(x:number)=>eave+(f.height-eave)*Math.max(0,1-(x/half)**2)**.29
  const S:Face=(depth=0)=>(x,y)=>{
    const r=Math.abs(x)/half
    const turn=1-Math.sqrt(Math.max(0,1-clamp((r-.854)/.146)**2))
    const offset=.038*r*r+.217*clamp((y-1.925)/1.825)**1.53
    return [x,y,mix(z+offset,front,turn)-depth]
  }
  const skin=S()
  const strip=(mat:Finish,color:number,x0:number,x1:number,base:number|((x:number)=>number),top:(x:number)=>number,n:number)=>{
    m.patch(mat,color,(u,v)=>{
      const x=mix(x0,x1,u)
      return skin(x,mix(typeof base==='number'?base:base(x),top(x),v))
    },n,6)
  }
  const width=1.36,mullion=-.672,bottom=2.116,top=2.974
  strip(satin,silver,-half,half,1.119,()=>1.182,40)
  for(const d of sides)strip(satin,silver,d*(width-.004),d*half,1.182,roof,10)
  // The top destination box and two headlamp pots share one dark panel.
  const bezel=(x:number)=>3.578-.076*(x/1.234)**2-.142*(x/1.234)**16
  for(const d of sides)strip(satin,silver,d*1.234,d*width,3.054,roof,4)
  strip(satin,silver,-1.234,1.234,3.054,()=>3.096,36)
  strip(satin,silver,-1.234,1.234,bezel,roof,36)
  strip(carbon,black,-1.234,1.234,3.096,bezel,36)
  m.round(trim,0x343b42,S(.015),0,3.269,.482,.257,.019)
  m.sticker(ink,placard.service,S(.025),0,3.269,-.441,.221)
  // Gold face panel with radiused bottom corners in the stainless cowl.
  strip(lacquer,gold,-width,width,1.182,()=>2.004,32)
  for(const d of sides){
    m.patch(satin,silver,(u,v)=>{
      const x=width-.116*(1-u),h=.116*(1-Math.sqrt(1-u*u))
      return S(.006)(d*x,1.182+v*h)
    },8,1)
    m.patch(satin,silver,(u,v)=>{
      const y=mix(2.004,3.054,v)
      return S(.005)(d*(width-u*.107*v),y)
    },3,6)
  }
  strip(carbon,black,-width,width,2.004,()=>bottom,36)
  strip(carbon,black,-width,width,top,()=>3.054,36)
  const lights=[[-1.217,-.749],[-.592,1.205]]
  let start=-width
  for(const [a,b] of lights){
    strip(carbon,black,start,a,bottom,()=>top,9)
    const center=(a+b)/2,h=top-bottom,w=b-a
    m.ring(rubber,black,S(.002),center,bottom+h/2,w,h,.001,.019,S(-.004),.047,6)
    m.patch(pane,0x34495a,(u,v)=>S(-.007)(mix(a,b,u),mix(bottom,top,v)),16,6)
    start=b
  }
  strip(carbon,black,start,width,bottom,()=>top,6)
  // Close the front and roof flange, keeping the full glazing unobstructed.
  m.patch(satin,silver,(u,v)=>{
    const x=half*Math.sin((u-.5)*Math.PI),y=roof(x)
    return [x,y,mix(skin(x,y)[2],front,v)]
  },36,2)
  m.patch(trim,0x4d5458,(u,v)=>{
    const x=mix(-half,half,u)
    return [x,1.119,mix(skin(x,1.119)[2],front,v)]
  },36,1)
  const belt=1.596
  m.patch(carbon,0x17151a,(u,v)=>S(.009)(2.184*(u-.5),belt+.108*(v-.5)),18,1)
  for(const d of sides)lamps(m,S,rear,d)
  badge(m,S,belt)
  // The two atlas slots have different heights, but the lettering on the
  // two ends of a set has identical physical proportions.
  const plate=rear?placard.tailNumber:placard.number
  const scale=plate[2]/plate[3]*placard.number[3]/placard.number[2]
  m.sticker(glyph,plate,S(.015),1.004,1.829,-.334*scale,.126)
  m.sticker(glyph,placard.operator,S(.015),-.993,1.829,-.471,.12)
  const seam=S(.018)
  m.tube(rubber,0x090a0c,[seam(-1.354,1.184),seam(mullion,1.184),seam(mullion,1.945),
    seam(mullion,2.569),seam(mullion,3.054)],.008,6)
  // The escape leaf has a separate return, recessed internal panel and
  // vertical pull. Keep the silver grip clear of the driver's wide pane.
  if(m.detailed){
    const back=S(-.046)
    m.sheet(desk,0xbabbaf,back,-1.34,f.floor,.02,2.099)
    m.ring(rubber,0x1f2327,back,-1.006,1.622,.628,.893,.024,.014,S(-.062))
    m.ring(rail,0x777d80,S(-.063),-1.006,1.622,.592,.86,.024,.018)
    m.tube(rail,0xd7d9d9,[[-.769,1.712,z+.101],[-.769,1.753,z+.164],
      [-.769,2.012,z+.164],[-.769,2.055,z+.101]],.014,8)
    m.box(desk,0x353a40,[.378,2.082,z+.212],[1.856,.037,.309])
    m.sheet(desk,0x3a3e42,back,.02,1.169,1.318,2.076)
    for(const d of sides)m.rod(rail,0x767976,[-1.007+d*.241,1.986,z+.095],[-1.007+d*.241,1.986,z+.108],.009)
  }
  // Single parked pantograph wiper at the lower edge of the wide pane.
  m.rod(rubber,black,S(.002)(.56,1.851),S(.039)(.56,1.851),.034,10)
  const arm=S(.046)
  m.rod(trim,0x282629,arm(.56,1.851),arm(-.107,2.129),.012)
  m.rod(trim,0x464143,arm(.55,1.83),arm(.191,1.991),.01)
  m.rod(rubber,black,arm(-.371,2.146),arm(.196,2.134),.011)
  apron(m,g,z)
}
