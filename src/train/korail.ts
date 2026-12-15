import type {TrainSpec} from './fleet'
import type {CarSpace} from './shell'
import {CoachMesh,alloy,chrome,darkGlyph,desk,flatAt,glyph,ink,led,mix,paint,pane,rail,rubber,sideAt,sides,trim,
  type Finish,type Rect,type Surface,type V} from './geometry.ts'
import {placard} from './printing.ts'

// Approximate proportions from 블루힐's photographs of the actual four sets.
// https://hnlee6.tistory.com/1767  5111 before renumbering (2008-06-17)
// https://hnlee6.tistory.com/1768  311047 (2023-10-13)
// https://hnlee6.tistory.com/1769  312014 and 312025 (2023-10-10 and 18)
// Oblique views of the same generations clarify the lamp bezels and side returns.
// https://commons.wikimedia.org/wiki/File:Korail_Class_311000_EMU.jpg
// https://commons.wikimedia.org/wiki/File:Korail_Class_311_(2nd_generation).JPG
// https://commons.wikimedia.org/wiki/File:둥글이_31151.jpg
// https://commons.wikimedia.org/wiki/File:331000호대_311B65편성.jpg
// https://commons.wikimedia.org/wiki/File:Korail_312000_(5th-gen),_Line_1,_Yongsan_(20240404).jpg
// https://commons.wikimedia.org/wiki/File:큐브(31219)_와_신주둥이(31215).jpg

type Edge=number|((x:number)=>number)
const at=(edge:Edge,x:number)=>typeof edge==='number'?edge:edge(x)
const seal=0x11161b,blue=0x123b91,black=0x1b2029

const reflector:Finish=[.19,.34,.114,2]
const lightMetal:Finish=[.32,.32,.103,2]

function lamps(m:CoachMesh,S:(d?:number)=>Surface,car:string,rear:boolean,d:number){
  const flat=car==='5111',round=car==='311047',white=car==='312025'
  const x=d*(flat?1.036:round?1.021:white?1.024:1.017),y=flat?1.331:round?1.403:white?1.594:1.487
  if(round){
    // The metal insert flares outwards, interrupting the red paint at the door seam.
    const cheek=(depth:number,inset:number):Surface=>(u,v)=>{
      const theta=(v-.5)*Math.PI
      const dx=mix(-.095-(.149-inset)*Math.cos(theta),.321,u)
      return S(depth)(x+d*dx,y+.032*u+Math.sin(theta)*(.149+.064*u**2-inset))
    }
    m.patch(trim,0x464744,cheek(.032,0),6,10)
    m.patch(lightMetal,0xbdbdb5,cheek(.039,.012),6,10)
  }else if(flat||white){
    const w=white?.238:.523,h=white?.312:.278,r=white?.027:.014
    m.round(rubber,seal,S(.049),x,y,w+.018,h+.019,r)
    m.ring(lightMetal,white?0x6c7175:0x706d65,S(.052),x,y,w,h,r,.018,S(.057))
    m.round(white?trim:lightMetal,white?0x292b30:0xb3afa3,S(.058),x,y,w-.035,h-.035,.008)
    if(m.detailed)for(const side of sides)for(const sign of sides){
      const a=x+side*(w*.5-.028),b=y+sign*(h*.5-.028)
      m.rod(trim,0x484643,S(.057)(a,b),S(.063)(a,b),.008,6)
    }
  }else{
    // The large diagonal pair of corner radii on 312014 gives the clear
    // cover its handed outline. An ordinary capsule loses the lower lip.
    const bezel=(inset:number,depth:number)=>{
      const rim:V[]=[]
      for(let j=0;j<4;j++){
        const radius=[.071,.179,.065,.176][j]
        const cx=(j===0||j===3?1:-1)*(.216-radius)
        const cy=(j<2?1:-1)*(.335-radius)
        for(let k=0;k<=5;k++){
          const angle=(j+k/5)*Math.PI/2
          const dy=cy+Math.sin(angle)*(radius-inset)
          rim.push(S(depth)(x+d*(cx+Math.cos(angle)*(radius-inset)+dy*.068),y+dy))
        }
      }
      return rim
    }
    const glass=bezel(.04,.059)
    m.loft(rubber,seal,bezel(0,.038),bezel(.014,.055),true)
    m.loft(lightMetal,0x62656a,bezel(.014,.055),glass,true)
    const center=S(.059)(x,y)
    for(let k=0;k<glass.length;k++){
      m.quad(reflector,0x525964,glass[k],glass[(k+1)%glass.length],center,center)
      if(m.detailed&&k%3===0){
        const [a,b]=glass[k]
        m.rod(trim,seal,S(.059)(a,b),S(.064)(a,b),.007,6)
      }
    }
  }
  for(const e of sides){
    const a=x+d*e*(round?.11:flat?-.114:white?0:.009),b=y+(flat||round?0:e*(white?.064:.133))
    const active=(e>0)!==rear
    const beam=rear?0xff1108:0xfff8ef
    const lens=e>0?0x87938e:white?0x982735:0x4a2727
    if(active){
      // Local lens scatter, batched into the glazing pass. The two UV
      // intervals select white headlights or the red tail markers.
      const width=rear?.51:.69
      m.sticker(pane,[rear?4:2,0,1,1],S(.106),a,b,width,width)
    }
    if(flat){
      // The 2008 set has two separate rectangular reflectors per side.
      m.round(rubber,seal,S(.061),a,b,.211,.173,.031)
      m.ring(reflector,e>0?0xdbd7cc:0x69635f,S(.067),a,b,.199,.161,.026,.018,S(.072))
      m.round(active?led:paint,active?beam:lens,S(.074),a,b,.163,.125,.018)
      if(m.detailed&&e>0)for(const sign of sides){
        m.rod(reflector,0xc3bcb2,S(.075)(a-.081,b+sign*.046),S(.075)(a+.081,b+sign*.046),.005,5)
      }
    }else if(white){
      const w=.154,h=.118
      m.ring(reflector,0xa5a196,S(.06),a,b,w+.007,h+.007,.019,.008,S(.066))
      m.round(paint,active?(rear?0x9c1412:0xbac2bd):lens,S(.067),a,b,w-.008,h-.01,.012)
      if(m.detailed){
        for(let j=0;j<4;j++)for(let k=0;k<5;k++){
          const cx=a+(k-2)*w*.171,cy=b+(j-1.5)*h*.217
          m.rod(active?led:reflector,active?beam:lens,S(.067)(cx,cy),S(.072)(cx,cy),.012,7)
        }
      }else if(active)m.round(led,beam,S(.068),a,b,w-.021,h-.021,.009)
    }else{
      const rad=round&&e<0?.079:round?.112:e>0?.125:.106
      m.rod(rubber,0x1d2127,S(.045)(a,b),S(.068)(a,b),rad+.009,20)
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
  const px=single?-.038:d*.099,py=sill-(single?.076:.192)
  const v=S(.094)
  const lower=flat?.278:round?.433:.49,upper=flat?.324:round?.98:1.074
  const low=flat?1.985:round?2.028:2.137,high=flat?2.409:round?2.52:2.526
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

/** Four independent cab profiles, all relative to the end of the car.
 * The windscreen is an opening in the loft, also used from the driver's eye. */
export function korailNose(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const flat=f.number==='5111',round=f.number==='311047',white=f.number==='312025'
  const classic=flat||round,blunt=!classic&&!white
  const red=round?0xe57771:flat?0xd32732:0xe65657
  const h=g.half,base=f.floor-.225,z=-f.length/2+.126
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.pow(Math.max(0,1-(x/h)**2),round?.66:.29)
  const S=(depth=0):Surface=>(x,y)=>{
    const r=Math.abs(x)/h,top=Math.max(0,y-1.82)/1.93
    // A nearly planar first-generation face, the bulbous 311047 and
    // two different corner radii for the later composite nose mouldings.
    const shoulder=(start:number)=>1-Math.sqrt(Math.max(0,1-(Math.max(0,r-start)/(1-start))**2))
    const sweep=flat?.02*r*r+.138*shoulder(.91):
      round?.154*r*r+.158*shoulder(.704):
      white?.038*r*r+.235*shoulder(.815):.062*r*r+.171*shoulder(.74)
    const rake=round?.226:flat?.013:white?.216:.267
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
    const [u,v,du,dv]=rect,face=S(.052)
    const mat=rect===plate&&classic?darkGlyph:
      rect===placard.ad4||rect===plate?glyph:ink
    // Leave a little more vertical gutter around the white wordmark so
    // the next row of ads is not sampled by the smaller mip levels.
    const margin=rect===placard.ad4?.053:0
    for(let i=0;i<12;i++){
      const a=x+w*(.5-i/12),b=a-w/12,t=y+height*(.5-margin),l=y-height*(.5-margin)
      m.card(mat,[u+i*du/12,v+dv*margin,du/12,dv*(1-2*margin)],face(a,t),face(b,t),face(b,l),face(a,l))
    }
  }
  const skin=white?paint:lightMetal
  const outer=flat?1.451:round?1.338:h
  const w=flat?1.369:round?1.216:white?1.317:1.161
  const edge=(x:number)=>Math.min(1,Math.abs(x)/w)
  const arc=(x:number)=>round?.078*edge(x)**2:flat?.008*edge(x)**4:.012*edge(x)**6
  const corner=(x:number)=>edge(x)**28*(classic?.096:.039)
  const bottom=(x:number)=>(flat?1.878:round?1.882:white?1.918:1.964)+arc(x)+corner(x)
  const top=(x:number)=>(flat?2.925:round?2.886:white?3.018:2.992)-.012*edge(x)**6-corner(x)
  const brow=(x:number)=>cap(x)-(round?.249:white?.092:blunt?.018:.087)-(round?.084:classic?.148:.016)*(x/outer)**12
  const lip=(x:number)=>white?1.299+.314*(x/outer)**16:
    round?1.092+.013*edge(x)**2:flat?1.055:base
  // Use the same horizontal divisions for all three pieces at the opening.
  // A full-width strip skips the corner vertices and leaks sky beside the seal.
  strip(skin,f.body,-w,w,base,bottom)
  strip(skin,f.body,-w,w,top,cap)
  strip(pane,0x0e2434,-w,w,bottom,top)
  for(const d of sides){
    const x=d*h
    strip(skin,f.body,w*d,x,base,bottom)
    strip(skin,f.body,w*d,x,bottom,top)
    strip(skin,f.body,w*d,x,top,cap)
    m.patch(skin,f.body,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [x,y,mix(S()(x,y)[2],g.front,u)]
    },1,6)
    strip(paint,classic?seal:blunt?0x1456a4:blue,d*w,d*outer,bottom,top,.009)
    strip(rubber,seal,d*w,d*(classic?outer:blunt?1.254:1.371),bottom,top,.019)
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
    strip(rubber,0x11181c,-w,w,x=>line(x)-q*.006,x=>line(x)+q*.038,-.001)
    strip(rubber,0x151819,-w,w,line,x=>line(x)+q*.024,.03)
    strip(rubber,0x11181c,q*(w-.01),q*(w+.019),x=>bottom(x)-.024,x=>top(x)+.024,-.002)
    if(!m.detailed)continue
    const steps=Math.ceil(32*w)
    // Connect the projecting outer gasket to its inside edge, including
    // the short return at each pillar seen obliquely from the driving seat.
    m.patch(rubber,seal,(u,v)=>{
      const x=mix(-w,w,u)
      return S(mix(.03,-.003,v))(x,line(x)+q*.014*v)
    },steps,1)
    m.patch(rubber,seal,(u,v)=>S(mix(.03,-.003,v))(q*w,
      mix(bottom(w)-.014*v,top(w)+.014*v,u)),6,1)
    m.patch(desk,0x343739,(u,v)=>{
      const t=2*u-1
      return S(-.003-v*.109)(t*(w+.042*v),line(t*w)+q*(.014+v*.027))
    },steps,4)
    m.patch(desk,0x283034,(u,v)=>{
      const t=2*u-1
      return S(-.112)(t*(w+.042+.05*v),line(t*w)+q*(.041+.042*v))
    },steps,1)
    const flange=(u:number,v:number)=>{
      const x=q*(w+.042*v)
      return S(-.003-.109*v)(x,mix(bottom(w)-.014-v*.027,top(w)+.014+v*.027,u))
    }
    m.patch(desk,0x393d3f,flange,6,4)
    m.patch(desk,0x26282a,(u,v)=>{
      const margin=.041+.042*v
      return S(-.112)(q*(w+.042+.05*v),mix(bottom(w)-margin,top(w)+margin,u))
    },6,1)
    strip(rail,0x9b9c99,q*(w+.092),q*(w+.096),bottom(w)-.083,top(w)+.083,-.112)
  }
  strip(paint,classic?red:blue,-outer,outer,lip,bottom,.009)
  strip(paint,classic?seal:blue,-outer,outer,top,brow,.009)
  const inner=classic?outer-.041:blunt?1.254:1.371
  const glassTop=(x:number)=>brow(x)-.024-(classic?.093:.119)*(x/inner)**18
  strip(paint,flat?0x1b3a8a:black,-inner,inner,top,glassTop,.018)
  strip(trim,seal,-inner,inner,x=>glassTop(x)-.013,glassTop,.022)
  strip(rubber,seal,-inner,inner,top,x=>top(x)+.053,.022)
  if(classic){
    const band=(x:number)=>bottom(x)-corner(x)-.156
    strip(paint,blue,-outer,outer,band,bottom,.017)
    strip(trim,seal,-outer,outer,x=>bottom(x)-.037,bottom,.025)
    strip(rubber,seal,.652,.76,bottom,flat?brow:top,.035)
    strip(round?lightMetal:trim,round?0xe6e6e2:0x33363a,.682,.725,bottom,top,.041)
    for(const d of sides)m.round(trim,seal,S(.034),d*.432,bottom(.432)-.077,.191,.031,.009)
    strip(rubber,black,.698,.708,lip,bottom,.033)
    if(round){
      strip(chrome,0x85898a,.695,.699,lip,bottom,.035)
      strip(trim,0x54534e,.702,.71,top,brow,.027)
      strip(paint,0xe87c74,-outer,outer,x=>band(x)-.154,band,.019)
    }else{
      strip(paint,0xed4c49,-outer,outer,x=>band(x)-.064,band,.019)
    }
    label(placard.ad4,0,round?1.471:1.242,round?.874:.878,.229)
    label(plate,0,round?1.244:1.433,round?.671:.549,.166)
    strip(chrome,0xb9bbb8,-outer,outer,x=>lip(x)-.026,lip,.016)
  }else{
    for(const d of sides){
      const x=d*h
      if(blunt){
        // The convex blue cheeks run over the shoulder to the roof seam.
        m.patch(paint,0x1456a4,(u,v)=>{
          const y=mix(base,g.eave,v)
          return [x+d*.004,y,mix(S(.025)(x,y)[2],g.front+.224,u)]
        },1,10)
        strip(paint,0x1456a4,d*inner,x,base,brow,.024)
      }else{
        // The Cube carries the set ID on the solid side ahead of the crew door.
        const end=g.front+.409
        m.patch(paint,blue,(u,v)=>{
          const y=mix(lip(x)+.306*u+.054*u**16,brow(x)+.039*Math.sin(Math.PI*u),v)
          return [x+d*.004,y,mix(S(.01)(x,y)[2],end,u)]
        },14,8)
        const [u,v,du,dv]=placard.setNumber
        m.sticker(glyph,[u+du*.033,v+dv*.085,du*.934,dv*.83],sideAt(x+d*.008),end-.185,2.212,-d*.264,.261)
      }
    }
    const lowerEdge=(x:number)=>lip(x)+(white?.073:0)+.045*(x/inner)**12
    strip(paint,black,-inner,inner,lowerEdge,bottom,.027)
    strip(rubber,seal,-inner,inner,lowerEdge,x=>lowerEdge(x)+.018,.028)
    const opening=white?1.267:1.092
    strip(rubber,0x10151c,-opening,opening,base,x=>1.108-.08*(x/opening)**20,.034)
    const accent=(x:number)=>bottom(x)-corner(x)-.139+.054*(x/inner)**4
    const width=white?.083:.113
    strip(paint,red,white?-.776:-inner,inner,accent,x=>accent(x)+width,.037)
    if(white)m.fill(paint,red,S(.037),[[-.776,accent(-.776)],[-.838,accent(-.776)+width],[-.776,accent(-.776)+width]])
    strip(chrome,0x858b96,-w,w,x=>bottom(x)-.018,x=>bottom(x)-.006,.034)
    strip(chrome,0xb5babb,-w,w,x=>top(x)+.006,x=>top(x)+.016,.034)
    const py=white?1.564:1.452,pw=white?1.151:.971,ph=white?.344:.391
    m.ring(rubber,0x0e1119,S(.036),0,py,pw,ph,.016,.016,S(.042))
    m.round(paint,0x252931,S(.043),0,py,pw-.031,ph-.031,.004)
    if(m.detailed)for(const d of sides)for(const e of sides){
      const a=d*(pw/2-.033),b=py+e*(ph/2-.038)
      m.rod(trim,0x80868b,S(.044)(a,b),S(.048)(a,b),.008,6)
    }
    label(placard.ad4,white?-1.122:0,white?1.815:1.524,white?.417:.864,white?.101:.201)
    label(plate,0,white?py:1.366,white?.937:.701,white?.248:.163)
  }
  // Both modern cars have a single glazed header and a central auxiliary lamp.
  const displayY=flat?3.199:round?3.116:white?3.285:3.221
  if(!classic){
    const span=white?1.171:1.179
    const arc=(x:number)=>displayY+.124+(white?.017:.071)*(1-(x/span)**2)-.074*(x/span)**20
    const sill=(x:number)=>displayY-.127+.026*(x/span)**20
    strip(rubber,seal,-span,span,sill,arc,.032)
    strip(reflector,0x36424b,-span+.03,span-.03,x=>sill(x)+.026,x=>arc(x)-.026,.036)
  }
  const box=(rect:Rect,x:number,w:number,h:number)=>{
    m.round(trim,0x1a2025,S(.041),x,displayY,w+.041,h+.033,.024)
    label(rect,x,displayY,w,h)
  }
  box(placard.destination,flat?0:round?-.143:-.514,flat?.622:round?.728:.642,flat?.243:.173)
  box(placard.service,flat?.997:round?.884:.5,.411,.16)
  if(!classic){
    m.rod(trim,0x838987,S(.034)(0,displayY),S(.046)(0,displayY),.071,18)
    m.rod(alloy,0xc3c9c9,S(.047)(0,displayY),S(.051)(0,displayY),.055,14)
    if(m.detailed)for(let i=0;i<6;i++){
      const a=.036*Math.cos(i*Math.PI/3),b=displayY+.036*Math.sin(i*Math.PI/3)
      m.rod(reflector,0xf0e6cb,S(.051)(a,b),S(.055)(a,b),.011,7)
    }
  }
  for(const d of sides){
    lamps(m,S,f.number,rear,d)
    wiper(m,S,f.number,bottom(0),d)
  }
}

// The 2008 photo shows the uncapped 5000-series head and stepped support.
// All three 2023 sets were photographed with the dust cover in place.
function coupling(m:CoachMesh,front:number,y:number,flat:boolean){
  const body=flat?0x514842:0x292d31
  m.box(trim,body,[0,y,front+.136],[.321,.247,.503])
  if(flat){
    const face=flatAt(front-.148)
    m.housing(trim,body,[0,y,front-.045],[.407,.336,.193],.039)
    m.ring(alloy,0x807269,face,0,y,.396,.301,.026,.043)
    m.round(rubber,seal,flatAt(front-.145),0,y,.323,.218,.021)
    m.rod(trim,0x71665f,[.043,y,front-.139],[.006,y,front-.279],.077,8,.036)
    m.box(trim,0x565453,[-.097,y-.016,front-.172],[.051,.086,.059])
    for(const d of sides){
      m.box(trim,0x554d45,[d*.321,y-.167,front+.078],[.422,.058,.133])
      m.box(alloy,0x89867d,[d*.514,y-.056,front+.083],[.108,.177,.054])
      m.rod(rubber,seal,[d*.514,y-.032,front+.067],[d*.514,y-.032,front+.031],.041,10)
      if(m.detailed)for(const s of sides){
        const x=d*.162,b=y+s*.115
        m.rod(trim,0x292825,face(x,b),[x,b,front-.161],.019,6)
      }
    }
    return
  }
  // Offset the crown and taper the folds towards the front of the cover.
  const ring=(z:number,w:number,h:number,shift:number):V[]=>{
    const profile=[[1,.42],[.74,.91],[.02,1],[-.83,.773],[-1,.13],[-.784,-.79],[-.42,-1],[.623,-.971],[.899,-.44]]
    return profile.map(([a,b],i)=>[w*a+shift,y+b*h-.068,front+z+.036*Math.sin(i*19+z*7)])
  }
  const a=ring(.126,.259,.201,0),b=ring(-.153,.242,.197,.021),c=ring(-.321,.191,.156,-.017)
  m.loft(rubber,0x202328,a,b,true)
  m.loft(rubber,0x292a2f,b,c,true)
  const center:V=[.036,y-.123,front-.296]
  for(let i=0;i<c.length;i++){
    m.quad(rubber,i%2?0x2f3134:0x222426,c[i],c[(i+1)%c.length],center,center)
  }
}

function modernApron(m:CoachMesh,f:TrainSpec,front:number){
  const white=f.number==='312025'
  const half=f.width/2
  const steel=0x3d4042
  // Recessed equipment and a narrower lower guard behind the two buffers.
  m.housing(rubber,seal,[0,.738,front+.286],[white?2.584:2.202,.562,.244],.077)
  m.box(trim,steel,[0,.342,front+.473],[2.024,.346,.117])
  m.box(trim,0x252729,[0,.169,front+.422],[2.027,.027,.055])
  for(const d of sides){
    if(white){
      const rows=[[.931,1.266],[.669,1.269],[.551,1.302],[.511,1.357]]
      const row=([h,width]:number[]):V[]=>{
        const k=(.925-h)*.067
        return [[d*width,h,front+.142+k],[d*1.376,h,front+.179+k],[d*1.49,h,front+.236+k],
          [d*1.541,h,front+.305+k],[d*half,h,front+.407],[d*half,h,front+1.081]]
      }
      for(let k=1;k<rows.length;k++)m.loft(paint,f.body,row(rows[k-1]),row(rows[k]))
      const edge=row(rows[0]).map(([x,y,z]):V=>[x,y-.018,z-.008])
      m.tube(trim,0x5b5955,edge,.006,5)
      m.tube(trim,0x706f69,row(rows.at(-1)!),.008,5)
    }else{
      // The 13th batch's blue skin terminates above this dark corner plate.
      const S=flatAt(front+.237)
      m.fill(trim,steel,S,[[d*.927,.469],[d*1.419,.469],[d*1.516,.539],[d*1.516,.933],[d*.927,.933]])
      m.fill(trim,steel,S,[[d*.784,.469],[d*.927,.469],[d*.927,.649],[d*.784,.616]])
      m.box(trim,0x343639,[d*1.487,.735,front+.644],[.059,.392,.815])
    }
    const x=d*(white?.852:.805)
    m.housing(trim,0x282a2d,[x,.853,front+.103],[white?.339:.423,.337,.261],.055)
    for(let k=0;k<5;k++){
      const y=.724+k*.058
      m.box(trim,0x626361,[x,y,front-.038],[white?.286:.371,.029,.066])
      if(m.detailed)m.box(trim,0x868784,[x,y+.013,front-.058],[white?.28:.365,.008,.027])
    }
    const socket=d*(white?1.182:1.288)
    m.housing(rubber,seal,[socket,.778,front+.171],[.134,.229,.163],.031)
    m.rod(alloy,0x767977,[socket,.798,front+.091],[socket,.798,front+.059],.034,8)
    m.rod(trim,0x525659,[d*.425,.687,front+.126],[d*.452,.586,front-.024],.047,8)
    m.rod(alloy,0x949493,[d*.452,.586,front-.024],[d*.46,.556,front-.044],.051,8)
  }
  m.tube(rubber,0x202224,[[-.46,.556,front-.044],[-.321,.404,front-.093],[-.152,.329,front-.118],
    [0,.31,front-.121],[.166,.338,front-.105],[.345,.442,front-.069],[.46,.556,front-.044]],.026,8)
  m.tube(rubber,0x252725,[[.452,.586,front-.024],[.557,.388,front-.018],[.911,.375,front+.021],
    [1.149,.452,front+.034],[white?1.182:1.288,.798,front+.059]],.016,6)
}

function classicApron(m:CoachMesh,front:number,round:boolean){
  const rows=round?[[.917,.462],[.714,.446],[.564,.384],[.487,.278],[.459,0],[.345,0]]:
    [[.917,.703],[.548,.668],[.484,.605],[.474,0],[.221,0]]
  m.box(rubber,0x0e1217,[0,.681,front+.417],[1.541,.523,.137])
  for(const d of sides){
    // The earlier flat plate tapers inwards. The later pressed skirt also
    // curls underneath and lifts at each corner of the running board.
    const row=([h,width]:number[]):V[]=>{
      const t=(.917-h)/(round?.572:.696)
      const point=(x:number,z:number,lift:number):V=>[
        d*(x-(round?.074:.082)*t*x/1.45),h+(round?t**3*lift:0),front+z+(round?.161*t**3:.063*t)]
      return [point(width,.148,0),point(.944,.179,0),point(1.253,.217,.018),
        point(1.387,.284,.072),point(1.436,.393,.13),point(1.436,.953,.13)]
    }
    for(let k=1;k<rows.length;k++){
      const p=row(rows[k-1]),q=row(rows[k])
      m.loft(lightMetal,round?0xb5b5b0:0xbcbcb6,p,q)
      if(rows[k-1][1]>.008)m.rod(trim,0x494846,p[0],q[0],.009,6)
    }
    m.tube(trim,0x696961,row(rows.at(-1)!),.011,6)
    const high=round?1.089:1.057
    const sill=(y:number):V[]=>[[d*.389,y,front+.068],[d*.937,y,front+(round?.123:.075)],
      [d*1.324,y,front+(round?.209:.087)],[d*1.481,y,front+(round?.283:.152)],[d*1.56,y,front+(round?.448:.293)]]
    const lip:Surface=(x,y)=>[d*x,y,front+.068]
    m.patch(alloy,0x999a95,(u,v)=>lip(.389*u,mix(.987-.1*u**9,high,v)),10,1)
    m.sheet(chrome,0xcdcfc9,lip,0,high,.389,high+.018)
    m.loft(alloy,0x999a95,sill(.887),sill(high))
    m.loft(chrome,0xcdcfc9,sill(high),sill(high+.018))
    m.loft(trim,0x575852,sill(.887),row(rows[0]).slice(0,5))
    const x=d*(round?.949:1.013)
    m.round(rubber,seal,flatAt(front+.129),x,.779,.196,.246,.044)
    m.rod(trim,0x5b5c5b,[x,.797,front+.131],[x,.797,front+.078],.07,10)
    m.rod(alloy,0xadaba7,[x,.797,front+.078],[x,.797,front+.051],.044,8)
    if(m.detailed){
      for(const s of sides)m.rod(trim,0x787870,[x+s*.072,.701,front+.13],[x+s*.072,.701,front+.117],.009,6)
    }
  }
  if(round){
    m.rod(alloy,0x878985,[.713,.883,front+.136],[.726,.742,front+.034],.049,8)
    m.rod(trim,0x56585a,[-.569,.871,front+.187],[-.592,.789,front+.162],.064,8)
    m.tube(rubber,seal,[[.726,.742,front+.034],[.716,.532,front-.041],[.769,.469,front-.063],
      [.963,.478,front-.031],[1.003,.538,front+.012],[.949,.797,front+.051]],.017,7)
    m.tube(rubber,0x232426,[[-.592,.789,front+.162],[-.474,.551,front+.01],[-.288,.431,front-.095],
      [-.079,.408,front-.122],[.124,.504,front-.137],[.174,.611,front-.101]],.031,8)
  }else{
    m.rod(alloy,0x858375,[-.623,.831,front+.141],[-.562,.686,front-.088],.051,12)
    m.tube(rubber,0x202022,[[-.562,.686,front-.088],[-.489,.53,front-.124],[-.358,.406,front-.147],
      [-.244,.367,front-.151],[-.093,.346,front-.15],[.103,.367,front-.128]],.031,9)
    m.rod(alloy,0x8a8178,[.078,.367,front-.128],[.231,.403,front-.105],.043,10)
    m.rod(trim,0x535350,[.184,.403,front-.105],[.195,.56,front+.139],.011,6)
  }
}

export function korailApron(m:CoachMesh,f:TrainSpec,front:number,y:number){
  coupling(m,front,y,f.number==='5111')
  if(f.number.startsWith('312'))modernApron(m,f,front)
  else classicApron(m,front,f.number==='311047')
}
