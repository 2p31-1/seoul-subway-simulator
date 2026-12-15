import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,alloy,chrome,darkGlyph,desk,glyph,ink,led,mix,paint,pane,rail,rubber,sides,trim,type Finish,type Rect,type Surface} from './geometry'
import {placard} from './printing'

type Edge=number|((x:number)=>number)
const at=(edge:Edge,x:number)=>typeof edge==='number'?edge:edge(x)
const seal=0x11161b,blue=0x123b91,black=0x1b2029

const reflector:Finish=[.19,.34,.114,2]
const lightMetal:Finish=[.32,.32,.103,2]

function lamps(m:CoachMesh,S:(d?:number)=>Surface,car:string,rear:boolean,d:number){
  const flat=car==='5111',round=car==='311047',white=car==='312025'
  const x=d*(flat?1.016:round?1.027:white?1.015:1.04),y=flat?1.3:round?1.511:white?1.599:1.496
  const width=flat?.492:round?.478:white?.235:.323
  const height=round?.316:flat?.255:white?.303:.517
  const r=flat?.014:white?.026:round?.151:.137
  if(round){
    // The stamped silver crescent runs past the edge of the red paint.
    m.patch(lightMetal,0xb4b2a9,(u,v)=>{
      const a=x+d*u*.365
      return S(.038)(a,y+u*u*.059+(.169-.024*u)*(2*v-1))
    },9,4)
    m.round(lightMetal,0xc4c2ba,S(.044),x,y,width+.014,height+.02,r)
  }
  const surround=round?0x686a6a:0x121318
  m.round(rubber,surround,S(.049),x,y,width+.018,height+.016,r)
  m.ring(lightMetal,round?0xb4b3ac:flat?0x82827a:0x797a7d,S(.052),x,y,width,height,r,.015,S(.058))
  m.round(trim,round?0x686763:0x181b1d,S(.057),x,y,width-.028,height-.027,Math.max(.003,r-.013))
  for(const e of sides){
    const a=x+(round?d*e*.108:flat?-d*e*.103:0),b=y+(flat||round?0:e*(white?.064:.107))
    const active=(e>0)!==rear
    const beam=rear?0xff1108:0xfff8ef
    const lens=e>0?0x87938e:white?0x982735:0x4a2727
    if(active){
      // Local lens scatter, batched into the glazing pass. The two UV
      // intervals select white headlights or the red tail markers.
      const width=rear?.51:.69
      m.sticker(pane,[rear?4:2,0,1,1],S(.106),a,b,width,width)
    }
    if(flat||white){
      const w=white?.154:.184,h=white?.118:.138
      m.ring(reflector,0xa5a196,S(.06),a,b,w+.007,h+.007,.019,.008,S(.066))
      m.round(paint,active?(rear?0x9c1412:0xbac2bd):lens,S(.067),a,b,w-.008,h-.01,.012)
      if(m.detailed){
        for(let j=0;j<4;j++)for(let k=0;k<5;k++){
          const cx=a+(k-2)*w*.171,cy=b+(j-1.5)*h*.217
          m.rod(active?led:reflector,active?beam:lens,S(.067)(cx,cy),S(.072)(cx,cy),.012,7)
        }
      }else if(active)m.round(led,beam,S(.068),a,b,w-.021,h-.021,.009)
    }else{
      const rad=round&&e<0?.079:round?.11:.104
      m.rod(rubber,0x111619,S(.056)(a,b),S(.068)(a,b),rad+.007,20)
      m.rod(reflector,0xbdb8ae,S(.068)(a,b),S(.075)(a,b),rad,20,rad-.008)
      m.rod(trim,0x4a4948,S(.075)(a,b),S(.079)(a,b),rad-.012,20)
      m.rod(active?led:paint,active?beam:lens,S(.08)(a,b),S(.084)(a,b),rad*.704,20)
      if(m.detailed)for(let k=0;k<8;k++){
        const u=a+rad*.81*Math.sin(k*.7854),v=b+rad*.81*Math.cos(k*.7854)
        m.rod(reflector,0xe1dfd1,S(.079)(u,v),S(.082)(u,v),.005,5)
      }
    }
  }
}

function wiper(m:CoachMesh,S:(d?:number)=>Surface,car:string,sill:number,d:number){
  const flat=car==='5111',round=car==='311047',single=flat||round
  if(single&&d>0)return
  const lean=flat?1:d
  const px=single?-.058:d*.09,py=sill-.081
  const v=S(.094)
  const lower=flat?.266:round?.433:.49,upper=flat?.712:round?.98:1.074
  const low=flat?2.054:round?2.028:2.137,high=flat?2.743:round?2.52:2.526
  const u=lean*mix(lower,upper,.56),h=mix(low,high,.56)
  m.rod(trim,seal,S(.022)(px,py),v(px,py),.046,12)
  m.rod(reflector,0x51514f,v(px,py),S(.103)(px,py),.022,9)
  m.tube(rubber,seal,[v(px,py),v(mix(px,u,.171),mix(py,h,.171)),S(.083)(u,h)],.011,7)
  m.rod(trim,0x383837,v(px,py+.021),S(.087)(u,h+.022),.005,6)
  const blade=(a:number,rise:number)=>S(.065)(lean*mix(lower,upper,a),mix(low,high,a)+rise)
  m.rod(rubber,0x0c1010,blade(0,0),blade(1,0),.012,7)
  m.rod(trim,0x313334,blade(.08,.017),blade(.92,.017),.005,6)
  m.rod(trim,0x171819,S(.085)(u,h),S(.057)(u,h),.018,7)
}

/** Four independent cab profiles, all measured relative to the end of the car.
 * The windscreen is an opening in the loft, also used from the driver's eye. */
export function korailNose(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const flat=f.number==='5111',round=f.number==='311047',white=f.number==='312025'
  const classic=flat||round,blunt=!classic&&!white
  const red=round?0xef747b:flat?0xd62029:0xe44747
  const h=g.half,base=f.floor-.225,z=-f.length/2+.126
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.pow(Math.max(0,1-(x/h)**2),round?.66:.29)
  const S=(depth=0):Surface=>(x,y)=>{
    const r=Math.abs(x)/h,top=Math.max(0,y-1.82)/1.93
    // A nearly planar first-generation face, the bulbous 311047 and
    // two different corner radii for the later composite nose mouldings.
    const shoulder=(start:number)=>1-Math.sqrt(Math.max(0,1-(Math.max(0,r-start)/(1-start))**2))
    const sweep=flat?.02*r*r+.12*shoulder(.91):
      round?.176*r*r+.127*shoulder(.704):
      white?.033*r*r+.241*shoulder(.81):.069*r*r+.153*shoulder(.74)
    const rake=round?.196:flat?.013:white?.068:.225
    const chin=(blunt?.057:round?.037:0)*Math.max(0,1.67-y)**2
    return [x,y,z+sweep+rake*top**2*(1-.82*r**7)+chin-depth]
  }
  const strip=(mat:Finish,col:number,a:number,b:number,lo:Edge,hi:Edge,depth=0)=>{
    const edge=S(depth)
    m.patch(mat,col,(u,v)=>{
      const x=mix(a,b,u)
      return edge(x,mix(at(lo,x),at(hi,x),v))
    },Math.max(4,Math.ceil(Math.abs(b-a)*16)),4)
  }
  const plate=rear?placard.tailNumber:placard.number
  const label=(rect:Rect,x:number,y:number,w:number,height:number)=>{
    const [u,v,du,dv]=rect,face=S(rect===placard.setNumber?.027:.046)
    const mat=rect===plate&&classic?darkGlyph:
      rect===placard.ad4||rect===plate||rect===placard.setNumber?glyph:ink
    for(let i=0;i<12;i++){
      const a=x+w*(.5-i/12),b=a-w/12,t=y+height/2,l=y-height/2
      m.card(mat,[u+i*du/12,v,du/12,dv],face(a,t),face(b,t),face(b,l),face(a,l))
    }
  }
  const skin=white?paint:lightMetal
  const outer=flat?1.431:round?1.331:white?1.493:1.548
  const w=flat?1.32:round?1.211:white?1.291:1.197
  const edge=(x:number)=>Math.min(1,Math.abs(x)/w)
  const arc=(x:number)=>round?.102*edge(x)**2:flat?.016*edge(x)**4:.023*edge(x)**6
  const corner=(x:number)=>edge(x)**24*(classic?.088:.036)
  const bottom=(x:number)=>(flat?1.785:round?1.919:white?1.993:1.902)+arc(x)+corner(x)
  const top=(x:number)=>(flat?2.993:round?2.942:white?3.103:3.013)-.029*edge(x)**6-corner(x)
  const brow=(x:number)=>cap(x)-(round?.182:white?.079:blunt?.134:.096)-(blunt?.261:round?.204:.137)*(x/outer)**10
  const lip=(x:number)=>white?1.319+.367*(x/outer)**20:
    round?1.174+.075*edge(x)**2:flat?1.026:.953+.183*(x/outer)**4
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
  // Inside the cab the deep reveal and flexible inner gasket follow the
  // actual opening. No interior overlay is placed across the driver's view.
  for(const q of sides){
    const line=q<0?bottom:top
    strip(rubber,0x11181c,-w,w,line,x=>line(x)+q*.038,-.001)
    strip(rubber,0x151819,-w,w,line,x=>line(x)+q*.024,.03)
    if(!m.detailed)continue
    m.patch(desk,0x343739,(u,v)=>{
      const x=mix(-w-.042*v,w+.042*v,u)
      return S(-.003-v*.109)(x,line(x)+q*(.014+v*.027))
    },38,3)
    strip(desk,0x283034,-w-.092,w+.092,x=>line(x)+q*.04,x=>line(x)+q*.083,-.111)
    const flange=(u:number,v:number)=>{
      const x=q*(w+.042*v)
      return S(-.003-.109*v)(x,mix(bottom(w)-.014-v*.027,top(w)+.014+v*.027,u))
    }
    m.patch(desk,0x393d3f,flange,6,4)
    strip(desk,0x26282a,q*(w+.039),q*(w+.088),bottom(w)-.04,top(w)+.04,-.111)
    strip(rail,0x9b9c99,q*(w+.088),q*(w+.092),bottom(w)-.04,top(w)+.04,-.111)
  }
  strip(paint,classic?red:blue,-outer,outer,lip,bottom,.009)
  strip(paint,classic?seal:blue,-outer,outer,top,brow,.009)
  const inner=classic?outer-.051:blunt?1.282:1.371
  const glassTop=(x:number)=>brow(x)-.024-(classic?.093:.119)*(x/inner)**18
  strip(paint,flat?0x1b3a8a:black,-inner,inner,top,glassTop,.018)
  strip(trim,seal,-inner,inner,x=>glassTop(x)-.013,glassTop,.022)
  strip(rubber,seal,-inner,inner,top,x=>top(x)+.053,.022)
  if(classic){
    strip(paint,blue,-outer,outer,x=>bottom(x)-corner(x)-.13,bottom,.017)
    strip(trim,seal,-outer,outer,x=>bottom(x)-.043,bottom,.025)
    strip(rubber,seal,.708,.79,bottom,flat?brow:top,.035)
    strip(round?chrome:trim,round?0xbabcbc:0x33363a,.726,.767,bottom,top,.041)
    if(flat){
      for(const x of [-1.252,.184,.99])m.round(trim,seal,S(.034),x,1.74,.145,.021,.007)
    }
    strip(rubber,black,.749,.756,base,bottom,.033)
    if(round){
      strip(chrome,0x85898a,.735,.739,base,bottom,.035)
      strip(trim,0x54534e,.745,.755,top,brow,.027)
    }
    label(placard.ad4,0,round?1.557:1.229,round?.824:.878,.219)
    label(plate,0,round?1.35:1.468,round?.606:.445,.164)
    strip(chrome,0xb9bbb8,-outer,outer,x=>lip(x)-.026,lip,.016)
  }else{
    // Deep, convex blue cheeks extend to the side seam on 312014.
    if(blunt)for(const d of sides){
      const x=d*h
      m.patch(paint,0x1161a5,(u,v)=>{
        const y=mix(base,g.eave,v)
        return [x+d*.006,y,mix(S(.035)(x,y)[2],g.front+.024,u)]
      },1,10)
      strip(paint,0x1462a4,d*1.253,d*outer,base,brow,.031)
    }
    const lowerEdge=(x:number)=>lip(x)+(white?.073:.05)+.056*(x/inner)**12
    strip(paint,black,-inner,inner,lowerEdge,bottom,.027)
    strip(rubber,seal,-inner,inner,lowerEdge,x=>lowerEdge(x)+.018,.028)
    if(white){
      label(placard.setNumber,1.422,2.173,.163,.32)
      // White return around the black equipment recess below the mask.
      strip(trim,0x12161a,-1.253,1.253,base,x=>1.096-.068*(x/1.253)**16,.015)
    }else{
      strip(trim,0x131a23,-1.236,1.236,base,x=>1.129-.09*(x/1.236)**8,.024)
    }
    const accent=(x:number)=>bottom(x)-corner(x)-.134
    strip(paint,red,white?-.776:-inner,inner,accent,x=>accent(x)+.069,.033)
    if(white)m.fill(paint,red,S(.033),[[-.776,accent(-.776)],[-.838,accent(-.838)+.069],[-.776,accent(-.776)+.069]])
    strip(chrome,0x858b96,-inner,inner,bottom,x=>bottom(x)+.012,.032)
    label(placard.ad4,white?-1.122:0,white?1.876:1.63,white?.392:.699,white?.092:.174)
    label(plate,0,white?1.596:1.42,white?.884:.664,white?.228:.178)
    for(const d of sides){
      strip(rubber,seal,d*.579,d*.592,white?1.398:1.108,white?1.824:1.747,.035)
      strip(trim,0x626975,d*.575,d*.582,white?1.398:1.121,white?1.81:1.717,.036)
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
    lamps(m,S,f.number,rear,d)
    wiper(m,S,f.number,bottom(0),d)
  }
}
