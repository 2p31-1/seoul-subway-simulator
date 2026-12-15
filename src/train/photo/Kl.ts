import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {led,paint,rubber,sideAt,sides,trim,type CoachMesh,type Surface} from '../geometry.ts'
import {placard} from '../printing.ts'
import {legend,moulding,windowBand} from './Km.ts'

// Ui-Sinseol LRT. The operator's UL102 has a centre escape leaf, a
// three-part view and a red service number. UL215 shows the side livery.
// https://www.ui-line.com/img/sub/car_front01.png
// https://ojsfile.ohmynews.com/PHT_IMG_FILE/2021/0908/IE002864150_PHT.jpg
// https://img.hani.co.kr/imgdb/resize/2017/0120/148483349152_20170120.JPG
// https://english.seoul.go.kr/wp-content/uploads/2017/08/Ui-Sinseol_6.jpg
const lemon=0xdad919,teal=0x065e9c,mask=0x171c24,seal=0x0c1118

function mark(m:CoachMesh,P:Surface,x:number,y:number,w:number,col:number){
  const at:Surface=(u,v)=>P(x+w*u,y+Math.abs(w)*v)
  m.fill(paint,col,at,[[-.5,-.21],[-.28,.22],[-.105,.22],[-.326,-.21]])
  m.fill(paint,col,at,[[-.5,-.21],[-.46,-.29],[-.16,-.29],[-.04,-.18],[-.32,-.18]])
  for(const dx of [.08,.4])m.fill(paint,col,at,[
    [dx-.27,-.26],[dx-.07,.18],[dx,.22],[dx+.125,.22],[dx-.086,-.225],[dx-.153,-.26]])
}
export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const S=moulding(m,f,g,[
    [-.225,0,0],[.259,0,0],[.26,.26,0],[.303,.34,0],[.42,.484,0],[.585,.626,0],
    [.814,.749,0],[.824,.753,.637],[.877,.774,.71],[1.026,.809,.748],[1.32,.835,.773],
    [1.61,.839,.773],[1.68,.831,.762],[1.7,.828,.737],[1.706,.827,0],[2.017,.814,0],
    [2.155,.771,0],[2.21,.684,0],[2.247,.566,0],[2.256,0,0]
  ],lemon,mask,.272,y=>.027*(y-.25)**2)
  const P=S(.016)
  for(const d of sides){
    // The central leaf includes its own window seal and a floor-height seam.
    m.sheet(paint,mask,P,d*.398,.809,d*.509,1.736)
    for(const [lo,hi] of [[-.225,.615],[.615,1.302],[1.302,1.883]])
      m.sheet(rubber,seal,S(.03),d*.435,lo,d*.452,hi)
    m.ring(rubber,0x0b1015,S(.022),d*.744,1.27,.51,.925,.061,.022)
    m.ring(trim,0x454950,S(.013),d*.746,1.27,.545,.959,.068,.012)
    const brow=(x:number)=>2.241-.073*x*x
    m.patch(paint,teal,(u,v)=>{
      const x=u*.959
      return P(d*x,brow(x)-v*.109)
    },10,1)
    // Droplet-shaped black lens surrounds with a round white projector.
    const shape:Surface=(x,y)=>S(.024)(d*x,y)
    m.fill(rubber,seal,shape,[[.53,.172],[.561,.227],[1.058,.625],[1.105,.643],
      [1.132,.569],[1.074,.284],[1.026,.177],[.965,.131],[.668,.093]])
    m.fill(trim,0x2e313a,(x,y)=>S(.029)(d*x,y),[[.603,.186],[1.077,.551],[1.027,.237],[.937,.166],[.684,.126]])
    const lamp=(depth:number)=>S(depth)(d*.894,.305)
    m.rod(trim,0x555762,lamp(.01),lamp(.063),.111,14,.106)
    m.rod(rear?paint:led,rear?0x51535c:0xfffbe9,lamp(.064),lamp(.071),.075,14)
    m.rod(rear?led:paint,rear?0xff3426:0x62181d,S(.028)(d*.704,.208),S(.053)(d*.704,.208),.035,10)
  }
  m.ring(rubber,seal,S(.018),0,1.27,.823,.924,.056,.028)
  m.ring(trim,0x373c44,S(.02),0,1.273,.85,.958,.077,.013)
  m.sheet(rubber,seal,P,-.444,1.802,.444,1.817)
  m.patch(paint,mask,(u,v)=>{
    const x=(2*u-1)*.834
    return P(x,-.223+v*.316*(1-(x/.834)**2))
  },18,1)
  m.sheet(rubber,seal,P,-.437,-.153,.437,-.115)
  m.round(rubber,seal,S(.02),0,1.95,.798,.302,.021)
  m.ring(trim,0x53565d,S(.031),0,1.95,.794,.301,.022,.017)
  legend(m,S,placard.destination,0,1.95,.686,.214)
  legend(m,S,rear?placard.tailNumber:placard.number,.687,1.925,.416,.112,true)
  mark(m,S(.026),0,.5,.55,lemon)
  m.box(rubber,0x1a2028,[0,f.floor-.248,-f.length/2+.33],[2.44,.067,.385])
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const side=Math.sign(x),P=sideAt(x+side*.004),b=f.floor
  windowBand(m,f,x,z0,z1,mask,.718,1.973)
  const door=Math.abs(x)<f.width/2-.02,cab=Math.abs(z0+f.length/2-.48)<.001
  // Narrow blue cantrail, deep charcoal kick strip with a curved leading corner.
  if(!door){
    const end=f.doors.some(d=>Math.abs(z1-d+f.doorWidth/2)<.01)?z1+f.doorWidth:z1
    m.sheet(paint,teal,P,z0,b+1.979,end,b+2.13)
    if(cab){
      mark(m,P,z0+.444,b+.454,-side*.48,0x174278)
      m.sheet(paint,0x174278,P,z0+.154,b+.252,z0+1.191,b+.269)
    }
  }
  const lo=door?.015:-.218
  if(cab){
    m.patch(paint,mask,(u,v)=>P(z0+(z1-z0)*u,b+lo+v*(.074-lo)*Math.sqrt(Math.min(1,u*4))),10,1)
  }else m.sheet(paint,mask,P,z0,b+lo,z1,b+.074)
}
