import type * as T from 'three'
import {roadKit,type Point} from './road-models.ts'

type Model='kia'|'truck'|'van'
type Kit=ReturnType<typeof roadKit>
const white=0xe9f7ff,red=0xd62328
const dimensions={
  // bumper to bumper, front axle offset, wheelbase, tyre radii, half width
  kia:[4.905,1.493,2.85,.337,.337,.93],
  truck:[5.155,1.388,2.64,.323,.278,.87],
  van:[5.255,1.6375,3.275,.364,.364,.9975]
} as const

// A coloured strip between two points on sloping glass or bodywork.
// Reverse each pair on the left so the visible face always points out.
function pillar(k:Kit,s:number,a:Point,b:Point,width:number,color:number){
  const point=([x,y,z]:Point,d:number):Point=>[s*x,y,z+d*s*width/2]
  k.panel(point(a,1),point(a,-1),point(b,-1),point(b,1),color)
}
function block(k:Kit,x:number,y:number,z:number,w:number,h:number,l:number,color:number){
  const a=x-w/2,b=x+w/2,c=z-l/2,d=z+l/2,t=y+h
  k.panel([a,y,d],[b,y,d],[b,t,d],[a,t,d],color)
  k.panel([b,y,c],[a,y,c],[a,t,c],[b,t,c],color)
  k.panel([b,y,d],[b,y,c],[b,t,c],[b,t,d],color)
  k.panel([a,y,c],[a,y,d],[a,t,d],[a,t,c],color)
  k.panel([a,t,d],[b,t,d],[b,t,c],[a,t,c],color)
}

// Local +Z is the front. Distances are in metres. Wheelbase, length and
// height use the manufacturer's figures. Overhangs, wheels, pillars and
// lights are approximations from the side and three-quarter views.
export function commercialBody(kind:Model,distant:boolean):T.BufferGeometry{
  const kit=roadKit(distant)
  const {end,wheel,panel,paint,trim,complete}=kit
  const [length,axle,pitch,r1,r2,half]=dimensions[kind]
  const truck=kind==='truck',van=kind==='van',front=length*.5
  if(truck)porter(kit,distant)
  else if(van)staria(kit,distant)
  else k5(kit,distant)
  for(const s of [-1,1]){
    for(const [z,r] of [[axle,r1],[axle-pitch,r2]]){
      const x=s*(half+.008)
      if(distant){
        // Three panels keep a round contact silhouette even on the small
        // van and truck wheels. Retain a tread at each end for head-on views.
        const rim=(i:number,d=0):Point=>[x-s*d,r+r*Math.cos(i*Math.PI/4),z+s*r*Math.sin(i*Math.PI/4)]
        for(let i=1;i<7;i+=2)panel(rim(0),rim(i),rim(i+1),rim(i+2),trim)
        for(const i of [1,5])panel(rim(i+2),rim(i),rim(i,.2),rim(i+2,.2),trim)
        kit.side(x+s*.006,z,r*.63,r*.78,r*.74,0x838891)
        continue
      }
      wheel(x,z,r)
      if(truck&&z<0){
        // Narrower twin rear tyres. The inner rim is hidden by the outer.
        const tread=(i:number,w:number):Point=>[s*w,r+r*Math.cos(i*Math.PI/6),z+s*r*Math.sin(i*Math.PI/6)]
        for(let i=0;i<12;i++)panel(tread(i+1,.636),tread(i,.636),tread(i,.46),tread(i+1,.46),trim)
        block(kit,s*.671,.096,z-.323,.356,.524,.036,trim)
        continue
      }
      const arch=(i:number,radius:number):Point=>[x,r+radius*Math.sin(i*Math.PI/10),z+radius*Math.cos(i*Math.PI/10)]
      for(let i=0;i<10;i++){
        const a=s>0?i:i+1,b=s>0?i+1:i
        panel(arch(a,r+.006),arch(b,r+.006),arch(b,r+.048),arch(a,r+.048),trim)
      }
    }
    if(!distant){
      const z=truck?1.986:van?1.476:.784,h=truck?1.244:van?1.17:.914
      const x=s*(half+.098)
      block(kit,s*(half-.012),h,z,.204,.041,.075,trim)
      block(kit,x-.045*s,h+.028,z,.161,truck?.248:.125,.132,paint)
      end(z-.068,s*(half+.053),h+.043,.141,truck?.205:.09,trim)
      end(z+.068,s*(half+.053),h+.047,.145,.025,white,.48)
    }
  }
  end(front,0,truck?.457:van?.527:.327,.491,.114,0xffffff,0,11)
  end(-front,0,truck?.518:van?.644:.421,.491,.114,0xffffff,0,11)
  return complete()
}

// https://www.kia.com/kr/vehicles/k5/specification
function k5(k:Kit,distant:boolean){
  const {belt,end,side,panel,paint,trim,chrome,window}=k
  belt(paint,.139,.851,-2.354,2.377,.368,.93,-2.434,2.435)
  belt(paint,.368,.93,-2.434,2.435,.73,.924,-2.409,2.389)
  belt(paint,.73,.924,-2.409,2.389,.881,.872,-2.262,1.122)
  belt(window,.881,.855,-2.02,1.085,1.383,.711,-.912,.303)
  belt(paint,1.383,.716,-.912,.303,1.445,.604,-.735,.123)
  end(2.427,0,.546,1.382,.153,trim)
  end(-2.442,0,.726,1.277,.029,red,.52)
  if(!distant){
    end(2.443,0,.225,1.398,.266,0xffffff,0,18)
    end(2.429,0,.676,1.147,.021,chrome)
    end(-2.438,0,.223,1.49,.082,trim)
    end(-2.412,0,.777,1.58,.037,trim)
    end(-2.416,0,.774,1.55,.015,red,.53)
    end(-2.447,0,.608,.175,.029,chrome)
  }
  for(const s of [-1,1]){
    end(2.431,s*.674,.641,.343,.047,white,1.43)
    end(-2.441,s*.705,.6995,.31,.055,red,.84)
    pillar(k,s,[.864,.881,-.199],[.72,1.384,-.24],.086,trim)
    if(distant)continue
    pillar(k,s,[.867,.881,1.045],[.722,1.384,.274],.081,paint)
    pillar(k,s,[.867,.881,-1.78],[.722,1.384,-.86],.224,paint)
    pillar(k,s,[.867,.881,-1.304],[.722,1.384,-.728],.052,trim)
    side(.875*s,-.32,.879,2.728,.021,chrome)
    side(.938*s,.01,.246,2.14,.033,trim)
    for(const z of [-1.041,-.211,.942]){
      side(.937*s,z,.354,.013,.38,0x485359)
      if(z<0)side(.927*s,z+.14,.742,.208,.036,chrome)
    }
    // Zigzag running lights and the swept vertical tail returns.
    const strip=(z:number,x:number,y:number,u:number,v:number,col:number)=>{
      const a:Point=[x*s,y,z],b:Point=[u*s,v,z],c:Point=[u*s,v+.038,z],d:Point=[x*s,y+.038,z]
      if(s*z>0)panel(a,b,c,d,col,1.14)
      else panel(b,a,d,c,col,1.14)
    }
    strip(2.437,.518,.669,.613,.574,white)
    strip(2.437,.613,.574,.807,.628,white)
    strip(-2.446,.727,.503,.852,.708,red)
    end(2.439,s*.777,.281,.108,.184,trim)
    end(-2.442,s*.693,.244,.25,.037,red,.53)
    side(.906*s,-2.184,.748,.221,.046,red,.67)
    side(.946*s,.007,.314,1.916,.011,chrome)
  }
}

// https://www.hyundai.com/kr/ko/e/vehicles/porter2/intro
function porter(k:Kit,distant:boolean){
  const {belt,end,side,oval,paint,trim,chrome,window}=k
  belt(trim,.304,.61,-2.48,2.41,.682)
  belt(paint,.262,.808,.411,2.558,.649,.87,.411,2.492)
  belt(paint,.649,.87,.411,2.492,1.121,.852,.411,2.385)
  belt(window,1.121,.829,.46,2.39,1.855,.747,.503,1.874)
  belt(paint,1.855,.753,.503,1.874,1.97,.642,.546,1.72)
  belt(paint,.677,.854,-2.543,.317,.78)
  // Super Cab, extra-long 2WD. Leave the 2.86 m bed open above .78 m.
  block(k,0,.78,-2.512,1.711,.355,.061,paint)
  block(k,0,.78,.283,1.711,.355,.061,paint)
  if(!distant){
    end(2.564,0,.336,1.12,.236,trim)
    end(2.483,0,.762,.984,.041,chrome)
    oval(0,.91,2.456,.087,.047,chrome)
    end(2.466,0,.902,.129,.018,trim)
    end(-2.547,0,.859,1.63,.041,chrome)
    block(k,0,1.763,.333,1.503,.064,.061,paint)
    block(k,0,.508,-2.52,1.672,.166,.07,trim)
  }
  for(const s of [-1,1]){
    block(k,s*.834,.78,-1.116,.047,.355,2.812,paint)
    end(2.515,s*.642,.668,.186,.142,white,1.44)
    end(-2.561,s*.63,.5505,.26,.105,red,.84)
    pillar(k,s,[.838,1.121,.913],[.755,1.855,.924],.073,trim)
    if(distant)continue
    pillar(k,s,[.838,1.121,2.323],[.755,1.855,1.823],.115,paint)
    pillar(k,s,[.838,1.121,.571],[.755,1.855,.618],.152,paint)
    block(k,s*.722,1.135,.333,.064,.628,.061,paint)
    side(s*.864,-1.119,.85,2.834,.031,chrome)
    side(s*.864,-1.119,1.11,2.834,.025,trim)
    for(let i=0;i<5;i++)side(s*.869,.206-i*.657,.73,.079,.121,0x737c80)
    for(const z of [-2.32,-.15])side(s*.874,z,.794,.137,.049,0xf9ae41,.26)
    side(.876*s,.924,.426,.016,.675,trim)
    side(.872*s,1.058,.998,.094,.089,trim)
    end(2.509,s*.642,.645,.244,.33,trim)
    end(2.518,s*.642,.868,.203,.054,0xf5a546,.46)
    end(2.565,s*.654,.368,.157,.062,white,.57)
    end(-2.565,s*.787,.556,.06,.098,0xe87b1d,.57)
    end(-2.553,s*.691,.919,.131,.106,trim)
    end(-2.555,s*.691,.96,.1,.028,chrome)
  }
}

// https://www.hyundai.com/kr/ko/e/vehicles/the-new-staria-hybrid/intro
function staria(k:Kit,distant:boolean){
  const {belt,end,side,paint,trim,chrome,window}=k
  belt(trim,.142,.918,-2.54,2.541,.31,.983,-2.603,2.604)
  belt(paint,.31,.983,-2.603,2.604,.799,.9975,-2.591,2.571)
  belt(paint,.799,.9975,-2.591,2.571,1.018,.97,-2.569,2.33)
  belt(window,1.018,.97,-2.569,2.33,1.853,.863,-2.409,1.366)
  belt(paint,1.853,.871,-2.409,1.366,1.99,.705,-2.302,1.169)
  end(2.61,0,.452,1.678,.184,trim,0,distant?0:18)
  end(2.55,0,.834,1.785,.038,white,1.29)
  if(!distant){
    end(2.599,0,.325,1.78,.071,trim)
    end(-2.599,0,.814,1.47,.027,chrome)
    end(-2.614,0,.471,1.76,.036,trim)
    end(-2.449,0,1.781,.692,.035,red,.53)
  }
  for(const s of [-1,1]){
    for(const z of [-1.51,.443])pillar(k,s,[.979,1.018,z],[.874,1.853,z+.03],.093,trim)
    block(k,.876*s,.77,-2.528,.119,.816,.154,trim)
    end(2.613,s*.771,.456,.215,.15,white,1.35)
    end(-2.618,s*.876,.895,.096,.42,red,.84)
    if(distant)continue
    pillar(k,s,[.979,1.018,2.182],[.874,1.853,1.241],.088,paint)
    pillar(k,s,[.979,1.018,-2.41],[.874,1.853,-2.291],.119,trim)
    pillar(k,s,[.979,1.018,-.49],[.874,1.853,-.46],.035,trim)
    side(.997*s,-1.497,.776,1.71,.042,trim)
    side(.992*s,.45,.844,.338,.042,chrome)
    for(const z of [-.996,.43])side(1.002*s,z,.324,.018,.456,trim)
    for(const z of [.21,.646])side(.994*s,z,.895,.186,.051,chrome)
    end(2.611,s*.757,.416,.261,.23,trim)
    end(2.617,s*.769,.517,.217,.016,trim)
    end(2.617,s*.769,.447,.015,.169,trim)
    for(let i=0;i<4;i++)end(-2.611,s*.876,1.344+i*.056,.089,.037,red,.77)
  }
}
