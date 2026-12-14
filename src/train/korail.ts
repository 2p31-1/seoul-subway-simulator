import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,alloy,chrome,darkGlyph,glyph,ink,light,mix,paint,pane,rubber,sides,trim,type Finish,type Rect,type Surface} from './geometry'
import {placard} from './printing'

type Edge=number|((x:number)=>number)
const at=(edge:Edge,x:number)=>typeof edge==='number'?edge:edge(x)
const seal=0x11161b,blue=0x123b91,black=0x1b2029

/** Four independent cab profiles, all measured relative to the end of the car.
 * The windscreen is an opening in the loft, also used from the driver's eye. */
export function korailNose(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const flat=f.number==='5111',round=f.number==='311047',white=f.number==='312025'
  const classic=flat||round,blunt=!classic&&!white
  const red=round?0xdc616a:flat?0xd02432:0xd73943
  const h=g.half,base=f.floor-.225,z=-f.length/2+.126
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.pow(Math.max(0,1-(x/h)**2),.29)
  const S=(depth=0):Surface=>(x,y)=>{
    const r=Math.abs(x)/h,top=Math.max(0,y-1.82)/1.93
    // A nearly planar first-generation face, the bulbous 311047 and
    // two different corner radii for the later composite nose mouldings.
    const shoulder=(start:number)=>1-Math.sqrt(Math.max(0,1-(Math.max(0,r-start)/(1-start))**2))
    const sweep=flat?.02*r*r+.12*shoulder(.91):
      round?.162*r*r+.103*shoulder(.72):
      white?.033*r*r+.241*shoulder(.81):.069*r*r+.153*shoulder(.74)
    const rake=round?.145:flat?.013:white?.062:.212
    const chin=blunt?.057*Math.max(0,1.67-y)**2:0
    return [x,y,z+sweep+rake*top**2*(1-.82*r**7)+chin-depth]
  }
  const strip=(mat:Finish,col:number,a:number,b:number,lo:Edge,hi:Edge,depth=0)=>{
    const edge=S(depth)
    m.patch(mat,col,(u,v)=>{
      const x=mix(a,b,u)
      return edge(x,mix(at(lo,x),at(hi,x),v))
    },Math.max(4,Math.ceil(Math.abs(b-a)*16)),4)
  }
  const label=(rect:Rect,x:number,y:number,w:number,height:number)=>{
    const [u,v,du,dv]=rect,face=S(rect===placard.setNumber?.027:.046)
    const mat=rect===placard.number&&classic?darkGlyph:
      rect===placard.ad4||rect===placard.number||rect===placard.setNumber?glyph:ink
    for(let i=0;i<12;i++){
      const a=x+w*(.5-i/12),b=a-w/12,t=y+height/2,l=y-height/2
      m.card(mat,[u+i*du/12,v,du/12,dv],face(a,t),face(b,t),face(b,l),face(a,l))
    }
  }
  const skin=white?paint:alloy
  const outer=flat?1.452:round?1.294:white?1.504:1.553
  const w=flat?1.365:round?1.196:white?1.294:1.176
  const arc=(x:number)=>round?.109*(x/w)**2:flat?.017*(x/w)**4:.023*(x/w)**6
  const bottom=(x:number)=>(flat?1.785:round?1.965:white?1.987:1.901)+arc(x)
  const top=(x:number)=>(flat?2.993:round?2.994:white?3.101:3.009)-.032*(x/w)**6
  const brow=(x:number)=>cap(x)-(round?.213:white?.079:blunt?.134:.096)-(blunt?.261:round?.17:.137)*(x/outer)**10
  const lip=(x:number)=>white?1.319+.315*(x/outer)**18:
    round?1.174+arc(x):flat?1.026:.953+.183*(x/outer)**4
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
    strip(paint,classic?seal:blunt?0x1462a4:blue,d*w,d*outer,bottom,top,.009)
    strip(rubber,seal,d*w,d*(classic?w+.021:blunt?1.275:1.356),bottom,top,.014)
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
  const inner=classic?outer-.051:blunt?1.282:1.371
  strip(paint,flat?0x1b3a8a:black,-inner,inner,top,x=>brow(x)-.024,.018)
  strip(rubber,seal,-inner,inner,top,x=>top(x)+.053,.022)
  if(classic){
    strip(paint,blue,-outer,outer,x=>bottom(x)-.13,bottom,.017)
    strip(trim,seal,-outer,outer,x=>bottom(x)-.043,bottom,.025)
    strip(rubber,seal,.708,.79,bottom,flat?brow:top,.035)
    strip(round?chrome:trim,round?0xbabcbc:0x33363a,.726,.767,bottom,top,.041)
    if(flat){
      for(const x of [-1.252,.184,.99])m.round(trim,seal,S(.034),x,1.74,.145,.021,.007)
    }
    if(flat)strip(rubber,black,.749,.756,base,bottom,.033)
    label(placard.ad4,0,round?1.558:1.231,.874,.238)
    label(placard.number,0,round?1.35:1.468,round?.563:.426,.157)
    strip(chrome,0xb9bbb8,-outer,outer,x=>lip(x)-.026,lip,.016)
  }else{
    // Deep, convex blue cheeks extend to the side seam on 312014.
    if(blunt)for(const d of sides){
      const x=d*h
      m.patch(paint,0x1161a5,(u,v)=>{
        const y=mix(base,g.eave,v)
        return [x+d*.006,y,mix(S()(x,y)[2],g.front+.011,u)]
      },1,10)
      strip(paint,0x1462a4,d*1.253,d*outer,base,brow,.014)
    }
    strip(paint,black,-inner,inner,x=>lip(x)+(white?.073:.025),bottom,.019)
    if(white){
      label(placard.setNumber,1.422,2.173,.163,.32)
      // White return around the black equipment recess below the mask.
      strip(trim,0x12161a,-1.253,1.253,base,x=>1.096-.068*(x/1.253)**16,.015)
    }else{
      strip(trim,0x131a23,-1.236,1.236,base,x=>1.129-.09*(x/1.236)**8,.024)
    }
    strip(paint,red,white?-.839:-inner,inner,x=>bottom(x)-.136,x=>bottom(x)-.069,.029)
    strip(chrome,0x858b96,-inner,inner,bottom,x=>bottom(x)+.012,.032)
    label(placard.ad4,white?-1.122:0,white?1.876:1.63,white?.392:.699,white?.092:.174)
    label(placard.number,0,white?1.596:1.42,white?.957:.636,white?.256:.168)
    for(const d of sides){
      strip(rubber,seal,d*.579,d*.592,white?1.378:1.108,white?1.824:1.747,.029)
      strip(trim,0x626975,d*.575,d*.582,white?1.395:1.121,white?1.81:1.717,.033)
    }
  }
  // Glazed destination boxes sit behind the dark upper header.
  const displayY=flat?3.291:round?3.245:white?3.341:3.252
  const box=(rect:Rect,x:number,w:number,h:number)=>{
    m.round(trim,0x1a2025,S(.025),x,displayY,w+.06,h+.055,.034)
    label(rect,x,displayY,w,h)
  }
  box(placard.destination,flat?.059:round?-.466:-.514,flat?.608:.781,flat?.213:.178)
  box(placard.service,flat?1.058:round?.874:.57,.411,.16)
  if(white){
    m.rod(trim,0x838987,S(.021)(0,displayY),S(.036)(0,displayY),.067,18)
    m.rod(alloy,0xc3c9c9,S(.037)(0,displayY),S(.041)(0,displayY),.048,14)
  }
  for(const d of sides){
    const x=d*(flat?1.064:round?1.012:1.017),y=flat?1.302:round?1.539:white?1.606:1.496
    const width=flat?.505:round?.513:white?.249:.289,height=classic?.274:white?.312:.473
    const r=flat||white?.018:height*.48>width/2?width*.48:height*.48
    if(round)strip(alloy,0x979a99,d*.997,d*outer,x=>1.359+.049*x*x,x=>1.626+.052*x*x,.029)
    m.round(trim,seal,S(.044),x,y,width+.044,height+.044,r)
    m.round(chrome,0x9da4aa,S(.052),x,y,width,height,r)
    m.round(trim,0x353942,S(.061),x,y,width-.032,height-.032,r*.9)
    for(const e of sides){
      const a=x+(classic?d*e*(flat?-.112:.112):0),b=y+(classic?0:e*(white?.069:.109))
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
    if(classic&&d>0)continue
    const pivot=S(.104)(flat?-.058:round?-.055:d*.09,bottom(0)-.083)
    const lean=flat?1:d
    const end=S(.117)(lean*(flat?.535:.836),flat?2.382:2.366)
    m.rod(rubber,seal,pivot,end,.016,7)
    const start=flat?.286:.488,stop=flat?.754:1.11
    m.rod(trim,black,S(.121)(lean*start,flat?2.085:2.15),S(.121)(lean*stop,flat?2.775:2.562),.014,6)
    m.rod(trim,0x4a5358,S(.123)(lean*start,flat?2.105:2.17),S(.123)(lean*stop,flat?2.795:2.582),.005,5)
    m.rod(trim,seal,pivot,[pivot[0],pivot[1],pivot[2]-.027],.041,12)
  }
}
