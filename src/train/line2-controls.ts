import {CoachMesh,board,control,desk,light,rail,rubber,sides,topAt,trim,type V} from './geometry.ts'
import {placard} from './printing.ts'

const steel=0xb9b9b4,black=0x1e2021

/** One-handle controller with a shallow curved grip and a polished shaft.
 * Pivot retained at the origin so every notch moves the whole assembly. */
export function metroGrip(m:CoachMesh){
  m.rod(rail,steel,[0,0,0],[0,.125,0],.009,16)
  m.rod(trim,0x363738,[0,.01,0],[0,.037,0],.014,16,.009)
  m.rod(control,black,[0,.106,0],[0,.127,0],.013,16,.024)
  m.tube(control,0x292929,[[-.094,.117,.003],[-.074,.121,0],[-.04,.124,0],[.04,.124,0],[.074,.121,0],[.094,.117,.003]],.014,16)
  for(const d of sides){
    m.rod(control,0x282a2d,[d*.094,.117,.003],[d*.101,.115,.003],.014,16,.008)
    m.rod(rail,0x868885,[d*.063,.122,0],[d*.066,.121,0],.0144,16)
  }
}

/** Two removable switch plates, divided by the controller and its gated slot.
 * The smaller right-hand reverser and guarded buttons are visual fittings. */
export function metroWorktop(m:CoachMesh,x:number,b:number,z:number){
  const point=(u:number,v:number,h:number):V=>[x+u,b+h,z+v]
  const at=topAt(b+.726)
  const disc=(u:number,v:number,y:number,h:number,r:number,c:number,mat=control,r2=r)=>
    m.rod(mat,c,point(u,v,y),point(u,v,y+h),r,16,r2)
  const panel=(u:number,v:number,w:number,h:number)=>{
    m.housing(desk,0x313338,point(u,v,.723),[w,.006,h],.004,'y')
    m.ring(rail,0xa29f95,topAt(b+.727),x+u,z+v,w-.009,h-.009,.012,.002)
    for(const i of sides)for(const j of sides){
      const a=u+i*(w/2-.014),t=v+j*(h/2-.014)
      disc(a,t,.726,.002,.004,steel,rail)
      m.rod(trim,black,point(a-.002,t,.728),point(a+.002,t,.728),.0007,4)
    }
  }
  panel(-.382,.891,.564,.281)
  panel(.368,.891,.568,.281)
  panel(-.022,.891,.106,.268)
  panel(-.819,.899,.247,.252)
  m.round(rubber,0x060708,at,x-.022,z+.891,.042,.219,.003)
  m.ring(rail,0xcac7bc,topAt(b+.728),x-.022,z+.891,.051,.231,.003,.003)
  for(const d of sides)for(let i=0;i<15;i++){
    const tick=i===5?.014:.008
    m.box(board,0xe0d8bc,point(-.022+d*.033,.795+.0137*i,.729),[tick,.001,.002])
  }
  // Small instruction plates flank the neutral position.
  m.sticker(board,placard.driver,topAt(b+.728),x-.15,z+.884,.055,-.177)
  m.sticker(board,placard.cabStrip,topAt(b+.728),x+.391,z+.832,.404,-.097)
  const knob=(u:number,v:number,c:number,guard:boolean)=>{
    disc(u,v,.726,.007,.029,black,rubber)
    disc(u,v,.733,.006,.026,steel,rail,.024)
    disc(u,v,.739,.014,.022,black)
    disc(u,v,.753,.008,.019,c)
    disc(u,v,.761,.003,.019,c,control,.015)
    if(guard){
      for(const d of sides)m.box(rail,0x959590,point(u+d*.026,v,.748),[.004,.036,.048])
      m.box(trim,0x484d50,point(u,v-.023,.75),[.054,.039,.004])
      m.box(rail,steel,point(u,v-.021,.769),[.058,.006,.007])
    }
  }
  for(let j=0;j<2;j++)for(let i=0;i<5;i++){
    const u=-.606+.084*i,v=.832+j*.103
    const c=[0x309567,0xd32927,0x303435,0x469365,0xbc2929,0x28333b,0x892429,0xbd9439,0x373c40,0x1d8854][i+5*j]
    knob(u,v,c,i===1||i===4)
    m.box(board,0xd8cfb1,point(u,v+.037,.727),[.046,.002,.011])
  }
  for(let i=0;i<8;i++){
    const a=.214+.0505*i,v=.842
    disc(a,v,.727,.009,.016,0x878583,rail)
    disc(a,v,.736,.004,.012,black)
    m.rod(rail,steel,point(a,v,.739),point(a,v+.009,.761),.005,9)
    m.rod(control,i===5?0xb8352d:0x383838,point(a,v+.006,.755),point(a,v+.015,.779),.008,10,.006)
  }
  disc(.144,.861,.727,.014,.032,steel,rail)
  disc(.144,.861,.741,.008,.026,black)
  m.rod(rail,steel,point(.144,.861,.749),point(.123,.877,.812),.008,10)
  m.rod(control,black,point(.123,.877,.809),point(.12,.883,.836),.015,14)
  for(let i=0;i<4;i++){
    const a=.322+i*.084
    disc(a,.957,.727,.012,.029,steel,rail)
    disc(a,.957,.739,.012,.024,0x282929)
    m.box(control,0x656766,point(a,.957,.753),[.014,.023,.042])
  }
  for(let i=0;i<4;i++)for(let j=0;j<3;j++){
    const u=-.892+i*.048,v=.834+j*.068
    m.housing(control,0x46484b,point(u,v,.735),[.039,.017,.051],.004,'y')
    m.box(j===2&&i===2?light:rail,0x9daca1,point(u,v-.015,.744),[.021,.002,.005])
  }
  // Hinged rotary selector below the TGIS and a key barrel.
  m.housing(rail,steel,point(.746,.917,.727),[.113,.011,.103],.008,'y')
  disc(.746,.917,.731,.017,.036,0x272727)
  m.box(control,0x444547,point(.746,.917,.759),[.019,.038,.067])
  disc(.225,.957,.727,.017,.023,steel,rail)
  m.box(trim,black,point(.225,.957,.744),[.019,.003,.004])
}
