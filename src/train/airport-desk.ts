import {
  CoachMesh,board,control,desk,light,monitor,rail,rubber,sides,topAt,trim,
  type Surface,type V
} from './geometry.ts'
import {placard} from './printing.ts'
import {airportScreens} from './airport-display.ts'

const blueGrey=0x626a80,black=0x24252a,metal=0xbabdc5
const pitch=.404

// AREX delivery film PnVALjQA0xU, 01:58. The right TCMS turns inward.
// Slot 0 is the raised auxiliary monitor at the driver's left.
function panel(m:CoachMesh,x:number,b:number,z:number,slot:number){
  const aux=slot===0,dmi=slot===2
  const width=aux?.318:pitch,height=aux?.458:.349
  const offset=aux?-pitch*1.5-width/2:(slot-2)*pitch
  const slope=aux?-1.08:slot===3?.407:0
  const rise=(height-.349)*.5
  const plane=(d:number):Surface=>(u,v)=>[x+offset+u,b+.891+rise+v,
    z+.608+Math.abs(slope)*width*.5+slope*u-.308*(v+rise)+d]
  const rim=[[-1,1],[1,1],[1,-1],[-1,-1]].map(([i,j])=>plane(0)(width*.5*i,height*.5*j))
  m.loft(desk,blueGrey,rim,rim.map(([a,y]):V=>[a,y,z+.48]),true)
  m.quad(desk,blueGrey,rim[0],rim[1],rim[2],rim[3])
  m.rod(control,blueGrey,rim[0],rim[1],.012,12)
  if(aux)m.rod(control,blueGrey,rim[1],rim[2],.011,12)
  const w=width-.018,h=height-.031
  m.round(trim,0x10121b,plane(.004),0,0,w,h,.009)
  m.ring(control,0x393b41,plane(.005),0,0,w,h,.008,.005,plane(.012))
  m.round(control,black,plane(.012),0,0,w-.01,h-.01,.005)
  const sw=w-(dmi?.11:.076),sh=h-(dmi?.089:.048)
  m.ring(trim,0x0c0e13,plane(.014),0,0,sw+.015,sh+.015,.004,.008,plane(.0125))
  if(aux){
    // Dark standby glass, with two status bands and the blue power light.
    m.round(desk,0x242934,plane(.013),0,0,sw,sh,.003)
    for(const y of [-.066,.067])m.round(control,0x344464,plane(.014),0,y,.11,.027,.002)
    m.rod(light,0x365dff,plane(.014)(.121,-.197),plane(.018)(.121,-.197),.004,10)
  }else m.sticker(monitor,airportScreens[slot-1],plane(.013),0,0,sw,sh)
  for(const i of sides)for(const j of sides){
    const u=i*(w/2-.015),v=j*(h/2-.015)
    m.rod(rubber,0x101116,plane(.011)(u,v),plane(.015)(u,v),.005,10)
    m.rod(rail,metal,plane(.014)(u,v),plane(.017)(u,v),.0033,6)
  }
  if(!dmi)return
  function key(u:number,v:number){
    m.round(control,0xd5d5d0,plane(.014),u,v,.023,.021,.002,2)
    m.round(rubber,0x15171b,plane(.016),u,v,.019,.017,.002,2)
    m.round(control,0x696d73,plane(.017),u,v,.006,.002,.001,1)
  }
  for(const i of sides){
    for(let k=0;k<10;k++)key((k-4.5)*.028,i*.135)
    for(let k=0;k<6;k++)key(i*.161,(k-2.5)*.034)
  }
  for(let i=0;i<3;i++){
    const v=.133-i*.011
    m.rod(i?control:light,i?0x3c3e40:0xffbc39,plane(.014)(.159,v),plane(.018)(.159,v),.003,8)
  }
}

function controls(m:CoachMesh,x:number,b:number,z:number){
  const plate=(u:number,v:number,w:number,h:number,color:number)=>{
    m.housing(desk,color,[x+u,b+.719,z+v],[w,.008,h],.009,'y',3)
    for(const i of sides)for(const j of sides){
      const a=x+u+i*(w/2-.012),t=z+v+j*(h/2-.012)
      m.rod(rail,metal,[a,b+.723,t],[a,b+.726,t],.0035,8)
    }
  }
  const button=(u:number,v:number,ink:number,r=.018,guard=false)=>{
    const at=(h:number):V=>[x+u,b+.723+h,z+v]
    m.rod(rubber,black,at(0),at(.004),r+.006,16)
    m.rod(rail,metal,at(.004),at(.022),r+.004,16,r+.002)
    m.rod(control,ink,at(.022),at(.031),r,16,r-.002)
    if(guard){
      for(const d of sides)m.box(rail,metal,[x+u+d*(r+.004),b+.748,z+v],[.004,.044,.052])
      m.ring(control,0xeabb22,topAt(b+.724),x+u,z+v,.082,.084,.041,.009)
    }
  }
  const red=0xc53624,green=0x13a577,yellow=0xf7c613
  plate(-.376,.854,.391,.302,0x484b5c)
  button(-.463,.834,red,.032,true)
  button(-.236,.762,red,.03,true)
  button(-.236,.881,yellow,.031)
  for(const [i,ink] of [red,yellow,green,red].entries())button(-.483+i*.071,.95,ink)
  for(let i=0;i<3;i++)button(-.433+i*.054,.754,i===2?black:green,.014)
  m.housing(rail,metal,[x-.344,b+.731,z+.85],[.104,.014,.119],.007,'y')
  m.housing(rubber,black,[x-.344,b+.743,z+.85],[.076,.02,.096],.006,'y')
  m.rod(rubber,black,[x-.344,b+.751,z+.85],[x-.344,b+.817,z+.838],.033,12,.016)
  m.housing(control,0x373941,[x-.344,b+.823,z+.836],[.066,.022,.043],.008)
  // Shared animated master handle pivots at (0,.725,.896).
  plate(0,.862,.334,.315,black)
  m.ring(rail,0x888c93,topAt(b+.724),x,z+.896,.056,.22,.008,.004)
  m.round(rubber,0x090b0d,topAt(b+.725),x,z+.896,.048,.212,.004)
  m.sticker(board,placard.notch,topAt(b+.726),x-.05,z+.896,.038,-.211)
  m.rod(rail,0xf9b324,[x+.085,b+.722,z+.758],[x+.085,b+.739,z+.758],.019,12)
  m.housing(control,black,[x+.085,b+.75,z+.758],[.019,.034,.047],.005)
  m.rod(rail,metal,[x+.118,b+.723,z+.903],[x+.118,b+.821,z+.9],.009,10)
  m.rod(control,black,[x+.118,b+.807,z+.9],[x+.118,b+.841,z+.9],.024,16,.018)
  plate(.419,.963,.34,.171,black)
  m.sticker(board,placard.cabStrip,topAt(b+.724),x+.419,z+.947,.305,-.095)
  for(let i=0;i<8;i++)button(.285+i*.038,.999,i===6?red:black,.011)

  // Handset docked just below the raised return screen.
  const a=x-.684
  m.housing(rubber,0x13151a,[a,b+.737,z+.911],[.086,.041,.235],.012,'y')
  for(const i of sides){
    const t=z+.911+i*.079
    m.housing(control,black,[a,b+.77,t],[.074,.038,.064],.017,'y')
    for(let j=0;j<4;j++)m.box(rubber,0x131519,[a,b+.789,t-.012+j*.008],[.038,.002,.003])
  }
  m.housing(control,0x383b42,[a,b+.778,z+.911],[.046,.023,.116],.009,'y')
  for(let i=0;i<3;i++)for(let j=0;j<4;j++)
    m.box(control,0x90959a,[a+(i-1)*.011,b+.79,z+.887+j*.015],[.007,.002,.007])
}

// Dimensions estimated against a 3.12 m bodyshell. Assembly ends at the
// nose shelf (z+.48), leaving wipers and front glass to the exterior model.
export function airportDesk(m:CoachMesh,seat:number,b:number,z:number){
  const x=seat-.022
  m.housing(desk,blueGrey,[x,b+.634,z+.765],[1.284,.164,.57],.029)
  m.box(desk,0x363b49,[x,b+.303,z+.575],[1.21,.606,.19])
  m.housing(desk,blueGrey,[x-.79,b+.55,z+.785],[.37,.332,.61],.023)
  m.housing(desk,blueGrey,[x+1.16,b+.615,z+.724],[1.07,.202,.488],.021)
  m.housing(desk,blueGrey,[x+1.16,b+.757,z+.578],[1.07,.123,.196],.015)
  for(let i=0;i<4;i++)panel(m,x,b,z,i)
  controls(m,x,b,z)
}
