import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {alloy,chrome,clamp,darkGlyph,flatAt,gel,glyph,ink,led,mix,paint,pane,rubber,sideAt,sides,trim,
  type CoachMesh,type Finish,type Rect,type Surface,type V} from '../geometry.ts'
import {placard} from '../printing.ts'

// 321017 at the head of set 17, original red and blue door panels:
// https://commons.wikimedia.org/wiki/File:Korail_EMU321000_17th.JPG
// The less oblique 321916 gives the relative glazing, lamp and skirt profiles:
// https://commons.wikimedia.org/wiki/File:Korail_EMU_Class_321000_Front.jpg
// Escape-door reveal and coupler depth on the opposite side:
// https://commons.wikimedia.org/wiki/File:Korail_321921_at_Seobinggo_Station.jpg
// Dimensions below are estimates fitted to the simulator's shell and rail datum.
const blue=0x2151a3,red=0xd54450,seal=0x11161c,mask=0x1b222e
const silver:Finish=[.39,.29,.052,1]
type Skin=(depth?:number)=>Surface

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const s=Math.sign(x),b=f.floor,D=f.doorWidth
  const skin=sideAt(x+s*.003),mid=(z0+z1)/2
  if(Math.abs(x)<f.width/2-.02){
    // These strips inherit the displacement of the individual sliding
    // leaf. Leave the clear opening and its rubber reveal untouched.
    m.sheet(paint,blue,skin,z0,b+.017,z1,b+.628)
    m.sheet(paint,red,skin,z0,b+.628,z1,b+.773)
    m.sheet(paint,red,skin,z0,b+1.728,z1,b+1.861)
    const jamb=(z1-z0-Math.min(.565,D/2-.15))/2-.005
    for(const [a,z] of [[z0,z0+jamb],[z1-jamb,z1]])m.sheet(paint,red,skin,a,b+.773,z,b+1.728)
    return
  }
  // The red rectangle above a door belongs to the fixed lintel. Emit
  // each lintel only from the passenger bay immediately to its left.
  const eave=f.height-.251
  if(f.doors.some(d=>Math.abs(d-D/2-z1)<.001)){
    m.sheet(paint,red,skin,z1,b+1.87,z1+D,eave-.043)
    m.sheet(paint,blue,skin,z1,b-.163,z1+D,b-.093)
    for(const y of [eave-.241,eave-.091]){
      m.box(alloy,0xd2d2cd,[x+s*.007,y,z1+D*.5],[.013,.018,D])
    }
  }
  const cab=Math.abs(z0+f.length/2-.48)<.005
  if(cab){
    m.box(trim,0x5c5f61,[x+s*.004,b+1.044,z1-.012],[.009,2.484,.012])
    return
  }
  for(const y of [b-.058,b+.148,b+.354,eave-.241,eave-.091]){
    m.box(alloy,0xd2d2cd,[x+s*.006,y,mid],[.014,.02,z1-z0])
    if(m.detailed)m.box(trim,0x787979,[x+s*.006,y-.013,mid],[.009,.006,z1-z0])
  }
  if(Math.abs(z0-f.doors[0]-D/2)<.001){
    m.sticker(darkGlyph,placard.operator,sideAt(x+s*.016),mid,b+.261,-s*.732,.178)
  }
}

function plate(m:CoachMesh,mat:Finish,rect:Rect,skin:Surface,x:number,y:number,w:number,h:number){
  const [u,v,a,b]=rect,n=m.distant?4:12
  for(let i=0;i<n;i++){
    const l=x+w*(.5-i/n),r=l-w/n,t=y+h/2,q=y-h/2
    m.card(mat,[u+a*i/n,v,a/n,b],skin(l,t),skin(r,t),skin(r,q),skin(l,q))
  }
}

function lamps(m:CoachMesh,skin:Skin,rear:boolean){
  const n=m.detailed?22:12
  for(const s of sides){
    // The red marker is higher and further outboard than the headlamp.
    for(const tail of [false,true]){
      const x=s*(tail?1.04:.922),y=tail?1.873:1.676,r=tail?.081:.108
      const on=rear===tail,c=tail?0xff2116:0xffe8b3
      const p=(d:number)=>skin(d)(x,y)
      m.rod(rubber,0x1b1c22,p(-.038),p(.027),r*1.53,n,r*1.29)
      m.rod(trim,0x434451,p(.025),p(.039),r*1.28,n,r*1.09)
      m.rod(chrome,0xdcdad0,p(.038),p(.054),r*1.07,n,r)
      m.rod(rubber,seal,p(.055),p(.059),r*.88,n)
      m.rod(on?led:gel,on?c:tail?0x75111a:0x939d9f,p(.06),p(.071),r*.81,n,r*.72)
      if(on)m.sticker(pane,[tail?4:2,0,1,1],flatAt(p(.094)[2]),x,y,tail?.41:.59,tail?.41:.59)
      if(m.detailed){
        for(const d of [-1,0,1]){
          const yy=y+d*r*.255
          m.rod(chrome,0xe2ded9,[x-r*.575,yy,p(.072)[2]],[x+r*.575,yy,p(.072)[2]],.0027,5)
        }
        for(const d of sides){
          const q=x+d*r*1.17
          m.rod(chrome,0xaaa598,skin(.032)(q,y),skin(.046)(q,y),.007,6)
        }
      }
    }
  }
}

function wiper(m:CoachMesh,skin:Skin){
  // Single transverse wiper on the wide opening, parked towards the
  // smaller emergency-door light. The driver's eye is behind negative X.
  const anchor=skin(.078),glass=skin(.049)
  m.rod(rubber,seal,skin(.008)(-.153,1.882),anchor(-.153,1.882),.043,12)
  m.rod(chrome,0x787877,anchor(-.153,1.882),skin(.086)(-.153,1.882),.018,9)
  m.tube(trim,0x1b1c22,[anchor(-.153,1.882),anchor(-.09,1.946),anchor(.19,2.207)],.014,7)
  m.rod(trim,0x394041,anchor(-.093,1.871),anchor(.194,2.187),.006,6)
  m.rod(trim,seal,anchor(.19,2.207),glass(.19,2.207),.021,7)
  m.tube(rubber,0x10141a,[glass(-.048,1.977),glass(.19,2.207),glass(.487,2.512)],.011,7)
  m.rod(trim,0x393b3d,skin(.064)(.004,2.045),skin(.064)(.384,2.422),.007,5)
}

function apron(m:CoachMesh,f:TrainSpec,g:CarSpace,skin:Skin){
  const end=-f.length/2,base=f.floor-.225,bottom=.239,h=g.half
  const taper=(y:number)=>clamp((base-y)/(base-bottom))
  const shell:Surface=(x,y)=>{
    const t=taper(y)
    const p=skin()(x/(1-.072*t),y)
    return [x,y,p[2]+.019*t+.075*t*t]
  }
  // Recess with rounded shoulders and a recessed back wall. The
  // upper edge continues through the lower edge of the main moulding.
  const aperture=(y:number)=>.453-.137*(1-Math.sqrt(1-clamp((.59-y)/.137)**2))
  const rim=(s:number,y:number)=>shell(s*aperture(y),y)
  const cavity=(p:V):V=>[p[0],p[1],end+.404]
  for(const s of sides){
    m.patch(silver,0xbebfc0,(u,v)=>{
      const y=mix(.453,base,v)
      return shell(s*mix(aperture(y),h*(1-.072*taper(y)),u),y)
    },m.distant?9:21,12)
    m.patch(silver,0xbebfc0,(u,v)=>{
      const y=mix(bottom,.453,v)
      return shell(s*u*h*(1-.072*taper(y)),y)
    },m.distant?9:21,3)
    m.patch(silver,0xadb1b3,(u,v)=>{
      const y=mix(bottom,base,v),p=shell(s*h*(1-.072*taper(y)),y)
      return [p[0],y,mix(p[2],g.front+.36,u)]
    },2,5)
    m.patch(trim,0x34353a,(u,v)=>{
      const p=rim(s,mix(.453,base,v))
      return [p[0],p[1],mix(p[2],end+.405,u)]
    },1,12)
    const x=s*.931
    const outer=(d:number):Surface=>(x,y)=>{
      const p=shell(x,y)
      return [x,y,p[2]-d]
    }
    m.round(rubber,seal,outer(.012),x,.799,.187,.237,.068)
    m.ring(trim,0x9a9a94,outer(.016),x,.799,.197,.247,.068,.012)
    m.rod(trim,0x525358,outer(.017)(x,.807),outer(.074)(x,.807),.063,9)
    m.rod(chrome,0x939698,outer(.074)(x,.807),outer(.086)(x,.807),.048,7)
    m.rod(trim,0x414244,outer(.003)(s*.67,.768),outer(.09)(s*.67,.768),.076,9)
  }
  const p=rim(1,.453),q=rim(-1,.453)
  m.quad(trim,0x363a3e,p,q,cavity(q),cavity(p))
  m.box(rubber,0x0a0c0f,[0,.738,end+.419],[.94,.606,.037])
  m.box(trim,0x343433,[0,.69,end+.196],[.526,.238,.42])
  m.housing(trim,0x787977,[0,.84,end+.071],[.425,.312,.244],.035)
  m.ring(chrome,0xbcbcb8,flatAt(end-.066),0,.84,.406,.304,.03,.032)
  m.round(rubber,0x1a1b1b,flatAt(end-.06),0,.84,.348,.253,.02)
  m.rod(trim,0x737270,[.086,.84,end-.06],[.042,.84,end-.18],.079,8,.044)
  m.box(trim,0x8b8a81,[-.085,.85,end-.086],[.064,.118,.055])
  if(m.distant)return
  m.rod(rubber,seal,[.042,.84,end-.18],[.042,.84,end-.182],.027,8)
  m.rod(trim,0x949395,[-.12,.85,end-.11],[-.035,.85,end-.11],.021,7)
  m.rod(trim,0x696968,[-.2,.932,end-.088],[-.2,.755,end-.088],.014,7)
  m.rod(trim,0xb6b5ac,[0,.687,end-.015],[0,.687,end-.081],.04,10)
  m.rod(rubber,seal,[0,.687,end-.081],[0,.687,end-.083],.021,9)
  for(const y of [.708,.972])for(const s of sides)
    m.rod(chrome,0x999897,[s*.117,y,end-.065],[s*.117,y,end-.086],.014,6)
  // Left-hand jumper cable and the heavier hose attached below the coupling.
  const lead=(x:number,y:number):V=>[x,y,shell(x,y)[2]-.092]
  m.tube(rubber,0x111316,[lead(.93,.8),lead(.96,.46),lead(.93,.39),lead(.86,.36),
    lead(.638,.36),lead(.57,.409),lead(.568,.48),lead(.67,.774)],.017,8)
  m.tube(rubber,0x18191b,[lead(-.67,.77),lead(-.62,.53),lead(-.539,.394),lead(-.401,.34),
    lead(-.243,.355),lead(-.118,.414),[0,.567,end+.032]],.032,9)
  m.box(trim,0x57595c,lead(.783,.365),[.041,.071,.046])
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const h=g.half,base=f.floor-.225,end=-f.length/2
  const cap=(x:number)=>g.eave+(f.height-g.eave)*Math.max(0,1-(x/h)**2)**.29
  const skin:Skin=(depth=0)=>(x,y)=>{
    const u=Math.min(1,Math.abs(x)/h)
    const corner=clamp((u-.676)/.324)
    const sweep=.092*u*u+.222*(1-Math.sqrt(1-corner*corner))
    const rake=(.195*(Math.max(0,y-1.59)/2.16)**2+.099*clamp((y-3.21)/.54)**3)*(1-.85*u**7)
    return [x,y,end+.132+sweep+rake-depth]
  }
  const nx=m.distant?10:m.detailed?24:18,nv=m.distant?6:m.detailed?12:8
  const low=1.98,top=2.948
  const span=(v:number)=>.79+.382*Math.sqrt(1-(1-v)**3)-.026*clamp((v-.94)/.06)**2
  const point=(x:number,y:number)=>skin()(x,y)
  const shoulder=(x:number)=>base+.134*Math.sqrt(1-clamp((Math.abs(x)-.364)/.146)**2)
  m.patch(silver,f.body,(u,v)=>{
    const x=h*(2*u-1)
    return point(x,mix(shoulder(x),low,v))
  },nx*2,4)
  m.patch(trim,0x484b50,(u,v)=>{
    const x=.51*(2*u-1),y=shoulder(x)
    return [x,y,mix(point(x,y)[2],end+.409,v)]
  },24,1)
  m.patch(silver,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI)
    return point(x,mix(top,cap(x),v))
  },nx*2,5)
  m.patch(silver,f.body,(u,v)=>{
    const x=h*Math.sin((u-.5)*Math.PI),y=cap(x)
    return [x,y,mix(point(x,y)[2],g.front,v)]
  },m.detailed?32:14,2)
  for(const s of sides){
    m.patch(silver,f.body,(u,v)=>point(s*mix(span(v),h,u),mix(low,top,v)),nx,nv)
    m.patch(silver,f.body,(u,v)=>{
      const y=mix(base,g.eave,v)
      return [s*h,y,mix(point(s*h,y)[2],g.front,u)]
    },1,7)
    // Short paired aerials immediately behind the roof roll.
    const x=s*1.26,y=cap(x),z=g.front+.152
    m.box(trim,0x545761,[x,y,z],[.126,.043,.247])
    m.rod(rubber,0x31363c,[x,y,z],[x,y+.125,z+.008],.046,8,.023)
  }
  // Nested U-shaped paint boundaries continue around the silver
  // cheeks. No opaque sheet crosses either window aperture.
  for(const [y0,width,color,depth,exponent] of [[1.164,1.314,red,.009,.302],[1.439,1.314,blue,.015,.458],[1.60,1.194,mask,.021,.50]]){
    const face=skin(depth)
    const radius=(y:number)=>width*(1-(1-clamp((y-y0)/(2.49-y0)))**2.7)**exponent
    m.patch(paint,color,(u,v)=>{
      const y=mix(y0,low,v*v)
      return face((2*u-1)*radius(y),y)
    },nx,nv)
    for(const s of sides){
      m.patch(paint,color,(u,v)=>{
        const y=mix(low,top,v)
        return face(s*mix(span(v),radius(y),u),y)
      },5,nv)
    }
    if(color===red)continue
    m.patch(paint,color,(u,v)=>{
      const x=width*(2*u-1)
      return face(x,mix(top,cap(x)-.002,v))
    },nx,7)
  }
  const frame=skin(.028),glass=skin(.017),bar=.584
  for(const narrow of [false,true]){
    const side=(u:number,v:number)=>narrow?mix(bar+.026,span(v)-.045,u):mix(.045-span(v),bar-.026,u)
    m.patch(pane,0x172937,(u,v)=>glass(side(u,v),mix(low,top,v)),narrow?7:nx,nv)
    for(const s of sides){
      const outer=(s>0)===narrow
      m.patch(rubber,seal,(u,v)=>{
        const x=side(s<0?0:1,v)
        return frame(x+s*u*(outer?.048:.027),mix(low,top,v))
      },2,nv)
      // Recess the inside edge into the lining so a view from the
      // driver's seat cannot see daylight around the rubber seal.
      m.patch(rubber,seal,(u,v)=>{
        const x=side(s<0?0:1,v)
        return skin(mix(.028,-.046,u))(x,mix(low,top,v))
      },1,nv)
      if(outer&&m.detailed){
        // Black inner finish over the exposed edge of the painted nose.
        m.patch(rubber,0x272d33,(u,v)=>{
          const x=side(s<0?0:1,v)+s*u*.081
          return skin(-.046+.038*u)(x,mix(low,top,v))
        },2,nv)
      }
      m.patch(rubber,seal,(u,v)=>{
        const t=s>0?1-v*.044:v*.044
        return frame(side(u,t),mix(low,top,t))
      },nx,4)
      m.patch(rubber,seal,(u,v)=>skin(mix(.028,-.046,v))(side(u,s>0?1:0),s>0?top:low),nx,1)
    }
  }
  // Structural joint around the emergency door, left when viewed head-on.
  const seam=skin(.034)
  for(const x of [bar,1.287]){
    m.patch(rubber,seal,(u,v)=>seam(x+u*.011,mix(1.119,top,v)),1,10)
  }
  for(const y of [1.119,top]){
    m.patch(rubber,seal,(u,v)=>seam(mix(bar,1.298,u),y+.009*v),12,1)
  }
  if(m.detailed)for(const x of [bar+.048,1.186]){
    for(let y=2.02;y<top;y+=.199)
      m.rod(chrome,0x9b9d9a,seam(x,y),skin(.039)(x,y),.005,6)
  }
  const visor=(width:number,base:number,height:number,d:number,color:number)=>{
    const sign=skin(d)
    m.patch(paint,color,(u,v)=>{
      const x=mix(-1,1,u)
      return sign(width*x,base+v*height*(.365+.635*Math.sqrt(1-x**6)))
    },nx*2,5)
  }
  visor(.836,2.937,.453,.029,0x0e1116)
  visor(.815,2.956,.412,.038,0x39414b)
  visor(.767,2.987,.344,.047,0x0b1116)
  plate(m,ink,placard.service,skin(.059),.451,3.122,.38,.198)
  plate(m,ink,placard.destination,skin(.059),-.218,3.122,.909,.205)
  plate(m,glyph,placard.emblem,skin(.037),0,1.441,.831,.222)
  const number=rear?placard.tailNumber:placard.number
  plate(m,darkGlyph,number,skin(.036),0,1.248,rear?.878:.667,.161)
  if(!m.distant){
    const z=(f.doors[0]+f.doors[1])/2+.81
    for(const s of sides)m.sticker(darkGlyph,number,sideAt(s*(h+.016)),z,f.floor+.259,-s*(rear?.54:.408),.117)
  }
  lamps(m,skin,rear)
  wiper(m,skin)
  apron(m,f,g,skin)
}
