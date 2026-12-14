import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,alloy,chrome,ink,light,mix,paint,pane,rubber,sides,trim,type Finish,type Rect,type Surface} from './geometry'
import {placard} from './printing'

type Edge=number|((x:number)=>number)
const at=(edge:Edge,x:number)=>typeof edge==='number'?edge:edge(x)
const seal=0x11161b,blue=0x123b91,black=0x1b2029

/** Four independent cab profiles, all measured relative to the end of the car.
 * The windscreen is an opening in the loft, also used from the driver's eye. */
export function korailNose(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const flat=f.number==='5111',round=f.number==='311047',white=f.number==='312025'
  const classic=flat||round,red=round?0xd15359:flat?0xc32837:0xd83943
  const h=g.half,base=f.floor-.225,z=-f.length/2+.126
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.pow(Math.max(0,1-(x/h)**2),.29)
  const S=(depth=0):Surface=>(x,y)=>{
    const r=Math.abs(x)/h,top=Math.max(0,y-1.82)/1.93
    const sweep=flat?.02*r*r+.13*r**18:round?.164*r*r+.07*r**7:.067*r*r+.15*r**9
    return [x,y,z+sweep+(round?.122:flat?.013:.084)*top**2-depth]
  }
  const strip=(mat:Finish,col:number,a:number,b:number,lo:Edge,hi:Edge,depth=0)=>{
    const edge=S(depth)
    m.patch(mat,col,(u,v)=>{
      const x=mix(a,b,u)
      return edge(x,mix(at(lo,x),at(hi,x),v))
    },Math.max(4,Math.ceil(Math.abs(b-a)*16)),4)
  }
  const label=(rect:Rect,x:number,y:number,w:number,height:number)=>{
    const [u,v,du,dv]=rect,face=S(.047)
    for(let i=0;i<12;i++){
      const a=x+w*(.5-i/12),b=a-w/12,t=y+height/2,l=y-height/2
      m.card(ink,[u+i*du/12,v,du/12,dv],face(a,t),face(b,t),face(b,l),face(a,l))
    }
  }
  const skin=white?paint:alloy,outer=flat?1.46:round?1.35:1.505,w=flat?1.375:round?1.248:1.283
  const arc=(x:number)=>round?.138*(x/w)**2:.021*(x/w)**2
  const bottom=(x:number)=> (flat?1.823:round?1.95:1.871)+arc(x)
  const top=(x:number)=> (flat?3.04:round?3.016:3.074)-.029*(x/w)**4
  const brow=(x:number)=>cap(x)-.091-.116*(x/outer)**10
  const lip=(x:number)=>white?1.149+.208*(x/outer)**14:round?1.228+arc(x):flat?1.104:1.073+.385*(x/outer)**8
  strip(skin,f.body,-h,h,base,bottom)
  strip(skin,f.body,-h,h,top,cap)
  strip(pane,0x0e2434,-w,w,bottom,top)
  for(const d of sides){
    const x=d*h
    strip(skin,f.body,w*d,x,bottom,top)
    m.patch(skin,f.body,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [x,y,mix(S()(x,y)[2],g.front,u)]
    },1,6)
    strip(paint,classic?seal:blue,d*w,d*outer,bottom,top,.009)
    strip(rubber,seal,d*w,d*(classic?w+.021:1.365),bottom,top,.014)
  }
  m.patch(skin,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI),y=cap(x)
    return [x,y,mix(S()(x,y)[2],g.front,v)]
  },48,1)
  m.patch(trim,black,(u,v)=>{
    const x=mix(-h,h,u)
    return [x,base,mix(S()(x,base)[2],g.front,v)]
  },40,1)
  strip(paint,classic?red:blue,-outer,outer,lip,bottom,.009)
  strip(paint,classic?seal:blue,-outer,outer,top,brow,.009)
  const inner=classic?outer-.051:1.37
  strip(paint,flat?0x1b3a8a:black,-inner,inner,top,x=>brow(x)-.024,.018)
  strip(rubber,seal,-inner,inner,top,x=>top(x)+.053,.022)
  if(classic){
    strip(paint,blue,-outer,outer,x=>bottom(x)-.13,bottom,.017)
    strip(trim,seal,-outer,outer,x=>bottom(x)-.043,bottom,.025)
    strip(rubber,seal,.73,.776,bottom,flat?brow:top,.035)
    if(flat)strip(rubber,black,.749,.756,base,bottom,.033)
    label(placard.ad4,0,round?1.583:1.287,.816,.223)
    label(placard.number,0,round?1.365:1.529,round?.531:.397,.148)
    strip(chrome,0xb9bbb8,-outer,outer,x=>lip(x)-.026,lip,.016)
  }else{
    strip(paint,black,-inner,inner,x=>lip(x)+.07,bottom,.019)
    strip(paint,red,white?-.86:-inner,inner,x=>bottom(x)-.115,x=>bottom(x)-.047,.029)
    strip(chrome,0x858b96,-inner,inner,bottom,x=>bottom(x)+.012,.032)
    label(placard.ad4,white?-1.122:0,white?1.793:1.616,white?.381:.685,white?.097:.182)
    label(placard.number,0,white?1.477:1.403,white?.868:.569,white?.26:.161)
    for(const d of sides)strip(rubber,seal,d*.579,d*.592,1.242,1.753,.029)
  }
  label(placard.destination,flat?.09:-.455,3.325,flat?.671:.863,flat?.235:.19)
  label(placard.service,flat?1.053:.743,3.321,.403,.152)
  for(const d of sides){
    const x=d*(flat?1.064:round?1.012:1.017),y=flat?1.377:round?1.623:white?1.466:1.517
    const width=flat?.505:round?.513:white?.249:.289,height=classic?.274:white?.312:.473
    const r=flat||white?.018:height*.48>width/2?width*.48:height*.48
    m.round(trim,seal,S(.044),x,y,width+.044,height+.044,r)
    m.round(chrome,0x9da4aa,S(.052),x,y,width,height,r)
    m.round(trim,0x353942,S(.061),x,y,width-.032,height-.032,r*.9)
    for(const e of sides){
      const a=x+(classic?d*e*.112:0),b=y+(classic?0:e*(white?.069:.109))
      const col=e>0?rear?0x525855:0xfffce9:rear?0xff1d13:white?0xb51c33:0x361e21
      const mat=(e>0)!==rear?light:paint
      if(flat||white){
        m.round(mat,col,S(.072),a,b,white?.142:.176,white?.102:.135,.017)
        if(m.detailed)for(let k=-2;k<=2;k++)m.rod(trim,0x888789,S(.075)(a-.066,b+k*.018),S(.075)(a+.066,b+k*.018),.002,4)
      }else{
        const rad=round&&e<0?.071:.101
        m.rod(chrome,0x868d91,S(.059)(a,b),S(.082)(a,b),rad,22)
        m.rod(mat,col,S(.082)(a,b),S(.089)(a,b),rad*.784,22)
      }
    }
    if(flat&&d>0)continue
    const pivot=S(.104)(flat?.06:d*.093,bottom(0)-.064)
    const end=S(.117)(d*.826,2.357)
    m.rod(rubber,seal,pivot,end,.016,7)
    m.rod(trim,black,S(.121)(d*.492,2.123),S(.121)(d*1.105,2.569),.012,6)
    m.rod(trim,seal,pivot,[pivot[0],pivot[1],pivot[2]-.027],.041,12)
  }
}
