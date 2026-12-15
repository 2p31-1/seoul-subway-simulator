import * as T from 'three'
import {canvasMap,type Surfaces} from './materials.ts'

// One draw per body type. Paint is the only part tinted per instance.
// UV tiles for the sign, plate, head and tail lamps share the paint shader.
const paint=-1,trim=0x19212b,rubber=0x191b20,chrome=0xbbc4ca,window=0x253948
export type RoadVehicle='sedan'|'suv'|'taxi'|'blue'|'green'
export function fleetMaterial(kit:Surfaces){
  const key='Seoul road vehicles'
  if(kit.has(key))return kit.material(key)
  const atlas=kit.keep(canvasMap(512,2048,c=>{
    c.fillStyle='white';c.fillRect(0,0,512,2048)
    const sign=(i:number,text:string,ink:string,paper:string,font=49)=>{
      c.fillStyle=paper;c.fillRect(0,i*64,512,64)
      c.fillStyle=ink;c.textAlign='center';c.font='bold '+font+'px Seoul,sans-serif'
      c.fillText(text,256,i*64+49,490)
    }
    sign(1,'605   개화동   ↔   후암동','#e6fe90','#101817')
    sign(2,'5012   가산동   ↔   용산역','#dcff8a','#101817')
    sign(3,'저상 전기버스    ♿','#f6faf9','#2161bf')
    sign(4,'친환경 전기버스    ♿','#ffffff','#58aa2a')
    sign(5,'서 울   TAXI','#1c2f51','#eeecca')
    sign(6,'605','#e4ff90','#111c19')
    sign(7,'5012','#e4ff90','#111c19')
    // Reflections and interior fittings share the atlas with the signs.
    // Draw only original shapes so the glass remains readable at mid range.
    for(let tile=8;tile<=10;tile++){
      c.save();c.translate(0,64*tile)
      c.beginPath();c.rect(0,0,512,64);c.clip()
      const light=c.createLinearGradient(0,0,0,64)
      light.addColorStop(0,'#0a1920');light.addColorStop(.28,'#2e4853')
      light.addColorStop(.71,'#667f89');light.addColorStop(.74,'#354d5a');light.addColorStop(1,'#0f1b26')
      c.fillStyle=light;c.fillRect(0,0,512,64)
      for(let j=0;j<6;j++){
        const x=j*95-32
        c.fillStyle='#0a1f3168';c.fillRect(x,10+j%3*6,90,43)
        c.fillStyle='#09182787';c.fillRect(x,8,7,43)
        c.fillStyle='#bcd6de45';c.fillRect(x+11,13+j%3*6,73,18)
      }
      if(tile===8){
        c.fillStyle='#15212a';c.fillRect(0,50,512,14)
        for(const x of [38,456])c.fillRect(x,0,7,52)
        c.fillStyle='#637480';c.fillRect(323,32,68,18)
        c.fillStyle='#1b2835';c.beginPath();c.ellipse(363,34,18,6,0,0,7);c.fill();c.fillRect(331,39,64,12)
        c.lineWidth=3;c.strokeStyle='#09131d'
        for(const x of [114,398]){
          c.beginPath();c.moveTo(x,59);c.lineTo(256,24);c.stroke()
          c.beginPath();c.moveTo(x,55);c.lineTo(256,20);c.stroke()
        }
      }else{
        c.fillStyle='#111d26b8';c.fillRect(0,45,512,19)
        c.fillRect(120,37,86,14);c.fillRect(305,37,86,14)
        if(tile===9){
          c.fillStyle='#93aaa6';c.fillRect(0,14,512,2)
          c.fillStyle='#e7c75d90';c.fillRect(360,17,7,40)
        }
      }
      c.fillStyle='#bfcfd921';c.beginPath();c.moveTo(-80,0);c.lineTo(342,0);c.lineTo(512,58);c.lineTo(385,58);c.fill()
      c.restore()
    }
    sign(11,'123가 5678','#27323a','#eeeee6',56)
    sign(12,'서울 70 바 1321','#22282a','#f3b740',56)
    sign(13,'서울 31 사 4237','#252828','#f2b43a',56)
    sign(14,'저상 전기버스','#f4f5ed','#185ac3',44)
    sign(15,'저상 전기버스','#f4f5ed','#5eb430',44)
    // Original side panels, route blinds and a dark perforated grille.
    for(const n of [16,17]){
      const blue=n===16
      sign(n,blue?'지구를 위한 작은 실천':'가까운 거리는 대중교통으로','#faf8ea',blue?'#106777':'#473887',32)
      c.fillStyle=blue?'#ff8062':'#97db52'
      for(const x of [27,485]){
        c.beginPath();c.arc(x,n*64+31,21,0,7);c.fill()
      }
    }
    c.fillStyle='#13151a';c.fillRect(0,18*64,512,64)
    c.strokeStyle='#44494c';c.lineWidth=2
    for(let y=0;y<60;y+=12)for(let x=0;x<512;x+=29){
      c.beginPath();c.moveTo(x,18*64+y+1);c.lineTo(x+14,18*64+y+8)
      c.lineTo(x+28,18*64+y+1);c.stroke()
    }
    sign(19,'E L E C T R I C','#cbcac7','#131b24',39)
    sign(20,'S E O U L','#f1f5f4','#155aba',42)
    sign(21,'S E O U L','#f9faf4','#67ac39',42)
    sign(22,'서울   개인','#26334a','#efe6d8',45)
    sign(23,'승차','#f2f3ef','#101b2a',48)
    for(let i=0;i<8;i++){
      const n=24+i
      const plate=i<4?['154가 8019','39마 1248','207서 4196','30무 8437'][i]:
        ['서울 70 사 5631','서울 74 사 1294','서울 31 아 3286','서울 33 사 7192'][i-4]
      sign(n,plate,'#1a222a',i<4?'#eeeee6':'#edbc40',55)
    }
    for(const n of [1,2,6,7]){
      // The dark gutters between cells remain legible on the bus blinds.
      c.fillStyle='#090d123a'
      for(let x=0;x<512;x+=3)c.fillRect(x,n*64,1,64)
      for(let y=0;y<64;y+=3)c.fillRect(0,n*64+y,512,1)
    }
  }))
  const material=new T.MeshStandardMaterial({map:atlas,vertexColors:true,roughness:.4,metalness:.19})
  material.onBeforeCompile=shader=>{
    shader.vertexShader='attribute vec2 finish; varying float lamp;\n'+shader.vertexShader.replace('#include <color_vertex>',`
      vColor=vec4(1.);
      #ifdef USE_COLOR
        vColor.rgb=color;
      #endif
      #ifdef USE_INSTANCING_COLOR
        vColor.rgb*=mix(vec3(1.),instanceColor.rgb,finish.x);
      #endif
      #ifdef USE_INSTANCING_COLOR
        // Stable plate variety without a per-car texture or render call.
        if(finish.y<=-10.){
          float id=fract(dot(instanceColor.rgb,vec3(193.3,71.9,103.)));
          float source=-finish.y;
          float slot=source==11.?24.+floor(id*4.):source==12.?28.+floor(id*2.):30.+floor(id*2.);
          vMapUv.y+=(source-slot)/32.;
        }
      #endif
      lamp=finish.y<=-10.?0.:finish.y;
    `)
    shader.fragmentShader='varying float lamp;\n'+shader.fragmentShader
      .replace('#include <roughnessmap_fragment>', `#include <roughnessmap_fragment>
        if(lamp<0.)roughnessFactor=.18;
      `)
      .replace('#include <emissivemap_fragment>', `
        totalEmissiveRadiance+=diffuseColor.rgb*max(lamp,0.);
        if(lamp<0.){
          vec3 sight=normalize(vViewPosition);
          float edge=pow(1.-abs(dot(normal,sight)),3.);
          float sky=smoothstep(-.17,.42,inverseTransformDirection(reflect(-sight,normal),viewMatrix).y);
          diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.24,.36,.47),(.15+.39*edge)*sky);
        }
      `)
  }
  material.customProgramCacheKey=()=>key
  kit.set(key,material)
  return material
}

// +Z is the front bumper. Vehicles travel on the right; the boarding
// doors are therefore on local -X and the driver sits on local +X.
export function roadBody(kind:RoadVehicle,distant=false){
  const positions:number[]=[],colors:number[]=[],index:number[]=[],uv:number[]=[],finish:number[]=[]
  type Point=[number,number,number]
  const color=new T.Color()
  const panel=(a:Point,b:Point,c:Point,d:Point,col:number,lamp=0,tile=0)=>{
    const i=positions.length/3
    if(col===window&&!distant&&!tile){
      tile=kind==='blue'||kind==='green'?9:10
      col=0xb9c9d3
    }
    if(tile>=8&&tile<=10)lamp=-1
    if(tile>=11&&tile<=13)lamp=-tile
    color.setHex(col===paint?0xffffff:col)
    positions.push(...a,...b,...c,...d)
    for(let j=0;j<4;j++){
      const light=(j<2&&(col===paint||col===0x185ec1||col===0x5eb430))?.68:1
      colors.push(color.r*light,color.g*light,color.b*light)
      finish.push(col===paint?1:0,lamp)
      uv.push(j===0||j===3?.01:.99,1-(tile+(j<2?.97:.03))/32)
    }
    index.push(i,i+1,i+2,i,i+2,i+3)
  }
  // A tapered belt between rectangular cross sections. Roof and glass
  // follow the sloped A and C pillars, including the longer SUV hatch.
  const belt=(col:number,lo:number,w:number,b:number,f:number,hi:number,W=w,B=b,F=f)=>{
    // Rounded changes in plan between the front, flanks and tail.
    // Preserve a full-width centre pane on glass and bevel the pillars.
    const radius=distant?0:Math.min(Math.min(w,W)*.24,Math.min(f-b,F-B)*.28,col===window?.105:.154)
    const corners=(y:number,a:number,front:number,back:number):Point[]=>{
      const ring:Point[]=[]
      for(let j=0;j<4;j++){
        const x=j===0||j===3?a-radius:radius-a
        const z=j<2?front-radius:back+radius
        for(let k=0;k<=(radius?3:0);k++){
          const theta=(j+k/3)*Math.PI*.5
          ring.push([x+Math.cos(theta)*radius,y,z+Math.sin(theta)*radius])
        }
      }
      return ring
    }
    const low=corners(lo,w,f,b),high=corners(hi,W,F,B)
    for(let i=0;i<low.length;i++){
      const k=(i+1)%low.length
      const pillar=col===window&&radius&&k%4!==0
      panel(low[k],low[i],high[i],high[k],pillar?trim:col)
      // Triangle fan at the top, with no repeated diagonal.
      if(i%2===0)panel(high[(i+2)%low.length],high[i+1],high[i],[0,hi,(F+B)*.5],col)
    }
  }
  const end=(z:number,x:number,y:number,w:number,h:number,col:number,light=0,tile=0)=>{
    const dx=Math.sign(z)*w*.5
    panel([x-dx,y,z],[x+dx,y,z],[x+dx,y+h,z],[x-dx,y+h,z],col,light,tile)
  }
  const side=(x:number,z:number,y:number,l:number,h:number,col:number,light=0,tile=0)=>{
    const dz=Math.sign(x)*l*.5
    panel([x,y,z+dz],[x,y,z-dz],[x,y+h,z-dz],[x,y+h,z+dz],col,light,tile)
  }
  const wheel=(x:number,z:number,r:number)=>{
    if(distant){side(x,z,.02,1.81*r,r*1.64,rubber);return}
    const sign=Math.sign(x),n=16
    const point=(a:number,size:number,offset:number):Point=>[x+sign*offset,r+Math.cos(a)*size,z+Math.sin(a)*size]
    for(let j=0;j<n;j++){
      const a=j*Math.PI*2/n,b=(j+1)*Math.PI*2/n
      panel(point(a,r,0),point(b,r,0),point(b,r,-.22),point(a,r,-.22),rubber)
      panel(point(a,r,0),point(b,r,0),point(b,.62*r,.015),point(a,.62*r,.015),rubber)
      panel(point(a,.62*r,.015),point(b,.62*r,.015),point(b,.26*r,.03),point(a,.26*r,.03),j%2?0xaaaead:0x495057)
      panel(point(a,.26*r,.03),point(b,.26*r,.03),point(b,0,.04),point(a,0,.04),chrome)
    }
  }
  const oval=(x:number,y:number,z:number,rx:number,ry:number,col:number,light=0)=>{
    const pos=(j:number):Point=>[x+rx*Math.cos(j*Math.PI/5),y+ry*Math.sin(j*Math.PI/5),z]
    for(let i=0;i<10;i+=2)panel(pos(i),pos(i+1),pos(i+2),[x,y,z],col,light)
  }
  if(kind==='blue'||kind==='green'){
    // Roof battery fairing, paired curbside doors and black window band,
    // based on https://www.etnews.com/20220418000180
    const blue=kind==='blue',body=blue?0x185ec1:0x5eb430
    belt(body,.29,1.15,-5.36,5.35,.46,1.22,-5.42,5.42)
    belt(body,.46,1.22,-5.42,5.42,1.29)
    // Bow the windscreen surround and carry the roof cap up to the
    // electric fairing. The glass sits just proud of the black gasket.
    belt(trim,1.29,1.23,-5.42,5.42,2.92,1.2,-5.37,5.35)
    belt(0xe4eceb,2.913,1.205,-5.38,5.35,2.96,1.209,-5.355,5.297)
    belt(body,2.96,1.209,-5.355,5.297,3.099,1.181,-5.249,5.103)
    belt(0xedeee9,3.024,1.18,-5.221,5.03,3.316,1.053,-5.052,4.88)
    belt(0xb4bbc0,3.316,.8,-2.86,1.85,3.42)
    if(!distant){
      // Fascia above the destination blind and narrow roof intake.
      end(5.368,0,2.784,1.97,.181,trim)
      end(5.378,0,2.847,1.193,.058,0x0a1016)
      end(5.43,0,.967,2.299,.157,trim)
      end(5.443,0,1.16,1.108,.069,0xffffff,.06,19)
      end(5.437,0,.353,1.247,.024,rubber)
    }
    for(const s of [-1,1]){
      const n=distant?1:8
      for(let j=0;j<n;j++)side(1.235*s,-5.17+(j+.5)*10.24/n,1.42,10.24/n-.08,1.28,window)
      if(!distant){
        side(1.236*s,0,2.21,10.34,.034,trim)
        side(1.205*s,3.59,2.972,1.67,.119,0xffffff,.04,blue?20:21)
        side(1.245*s,-1.386,.53,2.26,.71,0xffffff,0,blue?16:17)
        side(1.246*s,1.617,.748,1.119,.474,0xffffff,0,blue?3:4)
        side(1.246*s,2.621,1.161,.85,.143,0xf5f2e7)
        if(s>0)side(1.247,3.982,.573,1.424,.576,0xffffff,0,blue?16:17)
        end(5.367,.885*s,2.857,.267,.057,0xecf2ef,.68)
        for(const axle of [-3.28,2.47]){
          for(let i=0;i<12;i++){
            const arch=(j:number,r:number):Point=>[s*1.252,.53+Math.sin(j*Math.PI/12)*r,axle+Math.cos(j*Math.PI/12)*r]
            panel(arch(i,.51),arch(i+1,.51),arch(i+1,.622),arch(i,.622),0x21242b)
          }
        }
        for(const z of [-4.98,-2.55,1.37,4.89])side(1.247*s,z,.57,.13,.067,0xfba436,.63)
        for(const z of [-2.45,-1.28,1.34,3.35])side(1.246*s,z,.56,.022,.73,0x0d3669)
        for(let j=0;j<5;j++)side(s*1.246,-4.61,.64+j*.058,1.03,.031,trim)
        // Convex mirror and mounting arm.
        panel([s*1.06,2.78,5.32],[s*1.39,2.78,5.46],[s*1.39,2.89,5.46],[s*1.06,2.89,5.32],trim)
        end(5.48,s*1.39,2.17,.18,.65,trim)
        end(5.49,s*1.39,2.24,.14,.07,0xf7a532,.5)
        panel([1.163*s,.425,5.434],[.881*s,.459,5.434],[.733*s,.864,5.434],[1.162*s,.974,5.434],trim)
        for(let j=0;j<7;j++)end(5.453,s*(.674+.068*j),1.035,.029,.025,0xf4f6f7,1.63)
        panel([.83*s,.472,5.441],[.84*s,.467,5.441],[.62*s,1.006,5.441],[.601*s,1.007,5.441],0x1b3056)
        panel([.693*s,1.144,5.447],[1.124*s,1.146,5.447],[1.125*s,1.531,5.447],[1.061*s,1.348,5.447],body)
        for(const y of [.59,.81]){
          const cx=(y<.7?.991:.924)*s
          oval(cx,y,5.45,.092,.092,0x737e88)
          oval(cx,y,5.46,.064,.064,0xf8f7e5,y<.7?1.52:.47)
        }
      }else end(5.44,.91*s,.56,.44,.13,0xf8f7e5,1.4)
      side(1.242*s,-3.64,1.02,3.04,.32,0xffffff,0,blue?3:4)
      side(1.242*s,2.72,2.3,1.12,.4,0xffffff,.93,blue?6:7)
      side(1.24*s,0,.46,10.61,.085,0x262a2b)
      for(const z of [-3.28,2.47])wheel(s*1.27,z,.53)
      if(distant)end(5.44,.95*s,1.05,.46,.04,0xffe6b8,.8)
      end(-5.44,1.08*s,.57,.11,.63,0xec2221,.87)
      side(s*1.39,5.37,2.22,.23,.47,trim)
    }
    for(const z of [.14,4.48]){
      side(-1.25,z,.36,1.42,2.45,trim)
      for(const s of [-1,1])side(-1.261,z+s*.32,.59,.56,2.04,window)
      side(-1.27,z,.38,1.28,.07,chrome)
      if(!distant){
        for(const sign of [-1,1]){
          side(-1.266,z+sign*.41,.51,.026,1.092,0xf7b524)
          side(-1.267,z+sign*.34,1.641,.56,.046,rubber)
        }
        side(-1.27,z,.382,1.27,.051,0xf3bd32)
      }
    }
    side(-1.279,4.48,2.648,.56,.141,0xffffff,.11,23)
    end(5.432,0,1.151,2.197,1.513,0xffffff,0,8)
    end(5.45,0,.81,.79,.17,0xffffff,0,blue?14:15)
    if(!distant){
      oval(0,1.003,5.46,.119,.058,chrome)
      oval(0,1.003,5.47,.092,.04,trim)
    }
    end(5.44,0,1.123,2,.15,0x111a23)
    end(5.443,0,2.441,1.987,.302,0xffffff,1.04,blue?1:2)
    // Rear engine hatch, roof ventilation and reflective corner strips.
    if(!distant){
      end(-5.44,0,1.27,2.28,.21,body)
      end(-5.443,0,.39,2.26,.076,rubber)
      for(const s of [-1,1]){
        end(-5.454,s*1.08,.49,.128,.12,chrome)
        end(-5.453,s*.74,.58,.33,.1,0xfcd94e,.51)
        end(-5.449,s*1.08,1.12,.127,.081,0xffa92e,.54)
        for(let i=0;i<6;i++)side(1.038*s,-3.66+i*.34,3.114,.244,.121,trim)
      }
    }
    end(-5.43,0,1.52,2.1,1.03,window)
    end(-5.44,0,2.32,1.4,.31,0xffffff,.91,blue?6:7)
    for(const s of [-1,1])end(s*5.45,0,.51,.54,.199,0xffffff,0,12)
    for(let i=0;i<4;i++)end(-5.44,0,.86+i*.1,1.6,.047,trim)
  }else{
    // Proportions and lamp arrangements referenced from Hyundai Korea's
    // Sonata Taxi and Santa Fe exterior catalogues.
    const suv=kind==='suv',taxi=kind==='taxi'
    const h=suv?1.69:1.421,rear=suv?-2.061:-1.07,hood=suv?1.11:1.014,waist=suv?1.033:.882
    if(!distant){
      belt(trim,.118,.817,-2.13,2.14,.198,.867,-2.241,2.267)
      belt(paint,.198,.867,-2.241,2.267,.35,.928,-2.335,2.36)
      belt(paint,.35,.928,-2.335,2.36,.59,.941,-2.345,2.36)
    }else belt(paint,.149,.851,-2.23,2.19,.59,.941,-2.345,2.36)
    belt(paint,.59,.941,-2.345,2.36,suv?.91:.715,.928,-2.314,2.323)
    belt(paint,suv?.91:.715,.928,-2.314,2.323,waist,.881,-2.18,1.36)
    belt(window,waist,.867,suv?-2.163:-1.92,hood,h,.715,rear,.34)
    belt(paint,h,.722,rear,.36,h+.064,.637,rear+.127,.24)
    if(!distant){
      for(const s of [-1,1]){
        side(s*.944,.18,.56,2.26,.022,suv?rubber:chrome)
        side(s*.885,-.39,waist-.017,2.43,.024,chrome)
        for(const z of [-1.12,.025])side(s*.914,z,waist-.13,.183,.044,chrome)
        panel([s*.841,waist+.011,.695],[s*1.057,waist+.048,.696],[s*1.064,waist+.156,.692],[s*.871,waist+.126,.696],paint)
        side(s*1.057,.71,waist+.048,.147,.11,trim)
        end(.723,s*.986,waist+.086,.147,.018,0xf6f4ea)
        for(const z of [-.19,.92])side(s*.943,z,.258,.015,.319,trim)
        if(suv){
          side(s*.631,-.79,h+.093,2.38,.061,chrome)
          side(s*.949,.01,.188,2.22,.133,rubber)
        }
      }
      end(2.371,0,.231,1.473,.278,0xffffff,0,18)
      end(-2.353,0,.455,.85,.018,chrome)
      oval(0,suv?.839:.727,-2.331,.076,.037,chrome)
      if(suv)end(-2.133,0,h-.042,1.48,.089,trim)
    }
    for(const s of [-1,1]){
      const x=s*.875,X=s*.723
      for(const [lower,upper] of [[hood,.34],[-.21,-.21],[suv?-2.13:-1.89,rear]])
        panel([x,waist,lower-.055],[x,waist,lower+.055],[X,h,upper+.05],[X,h,upper-.05],lower<0&&lower>-.5?trim:paint)
      for(const z of [-1.46,1.44]){
        const r=suv?.38:.334
        wheel(s*.951,z,r)
        if(!distant){
          const ledge=(i:number,e:number):Point=>[s*.949,r+Math.sin(i*Math.PI/10)*e,z+Math.cos(i*Math.PI/10)*e]
          for(let i=0;i<10;i++)panel(ledge(i,r+.008),ledge(i+1,r+.008),ledge(i+1,r+.047),ledge(i,r+.047),suv?rubber:paint)
        }
      }
      if(!distant)end(-2.346,s*.679,.297,.218,.044,0xa51d25,.41)
      if(suv){
        end(2.351,s*.714,.612,.331,.27,trim)
        for(const d of [-1,1])end(2.358,s*.714+d*.139,.656,.034,.166,0xf4f9ff,1.48)
        end(2.361,s*.714,.717,.31,.042,0xe6f3fc,1.46)
        end(-2.356,.65*s,.541,.462,.165,trim)
        for(const d of [-1,1])end(-2.372,s*.65+d*.195,.552,.055,.139,0xd61924,.78)
      }else{
        if(!distant){
          end(2.372,s*.682,.41,.347,.153,trim)
          end(2.376,s*.705,.421,.214,.047,0xfff6dd,.94)
        }
        end(-2.347,s*.823,.532,.059,.167,0xef1d29,.68)
      }
      end(-2.369,.644*s,.598,.455,.046,0xd51629,.69)
    }
    const lamp=suv?.717:.65,width=suv?1.097:1.735
    end(2.352,0,lamp-.016,width,suv?.206:.074,suv?0xffffff:trim,0,suv?18:0)
    end(2.356,0,lamp+(suv?.012:.007),width,.028,0xf9f6ec,1.58)
    end(-2.357,0,.611,.91,.028,suv?trim:0xe51c27,suv?0:.74)
    for(const s of [-1,1])end(s*2.384,0,.365,.501,.126,0xffffff,0,taxi?13:11)
    if(taxi){
      for(const s of [-1,1])side(s*.95,.33,.419,.507,.145,0xffffff,0,22)
      belt(0xebeee3,h+.075,.28,-.41,-.13,h+.29,.24,-.37,-.14)
      end(-.42,0,h+.08,.5,.19,0xffffff,.8,5)
      panel([-.24,h+.08,-.11],[.24,h+.08,-.11],[.24,h+.27,-.11],[-.24,h+.27,-.11],0xffffff,.61,5)
    }
  }
  const geometry=new T.BufferGeometry()
  geometry.setAttribute('position',new T.Float32BufferAttribute(positions,3))
  geometry.setAttribute('color',new T.Float32BufferAttribute(colors,3))
  geometry.setAttribute('finish',new T.Float32BufferAttribute(finish,2))
  geometry.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
  geometry.setIndex(index);geometry.computeVertexNormals()
  return geometry
}
