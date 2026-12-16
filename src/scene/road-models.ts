import * as T from 'three'
import {canvasMap,type Surfaces} from './materials.ts'
import {commercialBody} from './road-commercial.ts'
import {busTerminals} from './bus-routes.ts'

// One draw per body type. Paint is the only part tinted per instance.
// UV tiles for the sign, plate, head and tail lamps share the paint shader.
const paint=-1,trim=0x19212b,rubber=0x191b20,chrome=0xbbc4ca,window=0x253948
export type RoadVehicle='sedan'|'suv'|'taxi'|'blue'|'green'|'kia'|'truck'|'van'
// Three 170×20 cells per row. Route subpanels reuse the same map and
// emissive shader as the running lights, including when cars are batched.
const terminals=Object.entries(busTerminals).filter(([,stops])=>stops[0]&&stops[1])
const routes=new Map(terminals.map(([number],i)=>[number,i]))
const atlasHeight=2048+20*Math.ceil(terminals.length/3)
const destination=(stop:string)=>stop.replace(/(광역|버스)?환승센터$|공영차고지$/,'').split('.').filter(Boolean).pop()||stop
export function fleetMaterial(kit:Surfaces){
  const key='Seoul road vehicles'
  if(kit.has(key))return kit.material(key)
  const atlas=kit.keep(canvasMap(512,atlasHeight,c=>{
    c.fillStyle='#101817';c.fillRect(0,2048,512,atlasHeight-2048)
    c.fillStyle='#ffed8c';c.font='bold 15px Seoul,sans-serif';c.textAlign='center'
    terminals.forEach(([,stops],i)=>{
      const from=destination(stops[0]),to=destination(stops[1])
      c.fillText(from+' ↔ '+to,85+i%3*170,2048+Math.floor(i/3)*20+15,162)
    })
    c.fillStyle='white';c.fillRect(0,0,512,2048)
    const sign=(i:number,text:string,ink:string,paper:string,font=49)=>{
      c.fillStyle=paper;c.fillRect(0,i*64,512,64)
      c.fillStyle=ink;c.textAlign='center';c.font='bold '+font+'px Seoul,sans-serif'
      c.fillText(text,256,i*64+49,490)
    }
    // A strip of individual LED glyphs keeps hundreds of local route
    // numbers on the same atlas without baking a texture for every bus.
    sign(1,'','#e6fe90','#101817',56)
    for(let n=0;n<10;n++)c.fillText(String(n),51.2*(n+.5),64+52,42)
    sign(2,'친환경 전기버스','#dcff8a','#101817')
    sign(3,'저상 전기버스    ♿','#f6faf9','#2161bf')
    sign(4,'친환경 전기버스    ♿','#ffffff','#58aa2a')
    sign(5,'서 울   TAXI','#1c2f51','#eeecca')
    sign(6,'하차','#f2f3ef','#101b2a',48)
    sign(7,'빈 차','#ff6948','#0c1216',56)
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
      }else{
        c.fillStyle='#111d26b8';c.fillRect(0,45,512,19)
        c.fillRect(120,37,86,14);c.fillRect(305,37,86,14)
        if(tile===9){
          c.fillStyle='#c9d6d2';c.fillRect(0,8,512,2)
          c.fillStyle='#93aaa6';c.fillRect(0,14,512,1)
          c.fillStyle='#e7c75d90';c.fillRect(360,17,7,40)
          c.strokeStyle='#b3c3c0';c.lineWidth=2
          for(const x of [64,162,260,358,456]){
            c.beginPath();c.moveTo(x,14);c.lineTo(x,18)
            c.moveTo(x-14,22);c.lineTo(x,18);c.lineTo(x+14,22);c.closePath();c.stroke()
          }
          c.fillStyle='#12212aba'
          for(const x of [148,343]){
            c.beginPath();c.ellipse(x,36,22,5,0,0,Math.PI*2);c.fill()
            c.beginPath();c.ellipse(x,44,32,6,0,0,Math.PI*2);c.fill()
          }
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
    for(const n of [1,2]){
      // The dark gutters between cells remain legible on the bus blinds.
      c.fillStyle='#090d123a'
      for(let x=0;x<512;x+=3)c.fillRect(x,n*64,1,64)
      for(let y=0;y<64;y+=3)c.fillRect(0,n*64+y,512,1)
    }
  }))
  const material=new T.MeshStandardMaterial({map:atlas,vertexColors:true,roughness:.4,metalness:.19})
  material.onBeforeCompile=shader=>{
    shader.vertexShader='attribute vec2 finish; varying float lamp; varying float enamel;\n'+shader.vertexShader.replace('#include <color_vertex>',`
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
          vMapUv.y+=(source-slot)*64./${atlasHeight}.;
        }
      #endif
      lamp=finish.y<=-10.?0.:finish.y;
      enamel=finish.x;
    `)
    shader.fragmentShader='varying float lamp; varying float enamel;\n'+shader.fragmentShader
      .replace('#include <roughnessmap_fragment>', `#include <roughnessmap_fragment>
        if(lamp<0.)roughnessFactor=.18;
        if(enamel>0.)roughnessFactor=.29;
      `)
      .replace('#include <emissivemap_fragment>', `
        totalEmissiveRadiance+=diffuseColor.rgb*max(lamp,0.);
        if(lamp < -1.5)totalEmissiveRadiance+=diffuseColor.rgb*vec3(.43,.39,.32);
        if(lamp<0.||enamel>0.){
          vec3 sight=normalize(vViewPosition);
          float edge=pow(1.-abs(dot(normal,sight)),3.);
          float sky=smoothstep(-.17,.42,inverseTransformDirection(reflect(-sight,normal),viewMatrix).y);
          // Modulate the reflected band by illumination through the
          // diffuse term, so a dark road never self-lights the clear coat.
          vec3 tint=lamp<0.?vec3(.24,.36,.47):vec3(.54,.62,.71);
          float gain=lamp<0.?.15+.39*edge:.035+.183*edge;
          diffuseColor.rgb=mix(diffuseColor.rgb,tint,gain*sky);
        }
      `)
  }
  material.customProgramCacheKey=()=>key
  kit.set(key,material)
  return material
}

// +Z is the front bumper. Vehicles travel on the right; the boarding
// doors are therefore on local -X and the driver sits on local +X.
export type Point=[number,number,number]
export function roadKit(distant=false,bus=false){
  const positions:number[]=[],colors:number[]=[],index:number[]=[],uv:number[]=[],finish:number[]=[]
  const color=new T.Color()
  const panel=(a:Point,b:Point,c:Point,d:Point,col:number,lamp=0,tile=0,
    bottom=.97,top=.03)=>{
    const i=positions.length/3
    if(col===window&&!distant&&!tile){
      tile=bus?9:10
      col=0xb9c9d3
    }
    if(tile>=8&&tile<=10)lamp=tile===9?-2:-1
    if(tile>=11&&tile<=13)lamp=-tile
    const endpoint=tile>=42?tile-42:-1
    const digit=tile>=32&&tile<42?tile-32:-1
    if(digit>=0)tile=1
    color.setHex(col===paint?0xffffff:col)
    positions.push(...a,...b,...c,...d)
    for(let j=0;j<4;j++){
      const light=(j<2&&a[1]<d[1]&&(col===paint||col===0x185ec1||col===0x5eb430))?.83:1
      colors.push(color.r*light,color.g*light,color.b*light)
      finish.push(col===paint?1:0,lamp)
      const u=j===0||j===3?.01:.99
      if(endpoint>=0)uv.push((endpoint%3+u)*170/512,1-(2048+Math.floor(endpoint/3)*20+(j<2?19:1))/atlasHeight)
      else uv.push(digit<0?u:(digit+u)/10,1-(tile+(j<2?bottom:top))*64/atlasHeight)
    }
    index.push(i,i+1,i+2,i,i+2,i+3)
  }
  // A tapered belt between rectangular cross sections. Roof and glass
  // follow the sloped A and C pillars, including the longer SUV hatch.
  const belt=(col:number,lo:number,w:number,b:number,f:number,hi:number,W=w,B=b,F=f,cap=true)=>{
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
      if(!cap)continue
      // Triangle fan at the top, with no repeated diagonal.
      if(!radius){
        if(i===0)panel(high[3],high[2],high[1],high[0],col)
      }else if(i%2===0)panel(high[(i+2)%low.length],high[i+1],high[i],[0,hi,(F+B)*.5],col)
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
  const wheel=(x:number,z:number,r:number,alloy=false)=>{
    const sign=Math.sign(x),n=16
    const point=(a:number,size:number,offset:number):Point=>[x+sign*offset,r+Math.cos(a)*size,z+Math.sin(a)*size]
    if(distant){
      if(!alloy){side(x,z,.02,1.81*r,r*1.64,rubber);return}
      const rim=(i:number)=>point(sign*i*Math.PI/4,r,0)
      for(let i=1;i<7;i+=2)panel(rim(0),rim(i),rim(i+1),rim(i+2),rubber)
      return
    }
    for(let j=0;j<n;j++){
      const a=sign*j*Math.PI*2/n,b=sign*(j+1)*Math.PI*2/n
      panel(point(b,r,0),point(a,r,0),point(a,r,-.22),point(b,r,-.22),rubber)
      panel(point(a,r,0),point(b,r,0),point(b,.62*r,.015),point(a,.62*r,.015),rubber)
      if(alloy){
        panel(point(a,.62*r,.015),point(b,.62*r,.015),point(b,.56*r,.018),point(a,.56*r,.018),chrome)
        const spoke=(t:number)=>point(t+sign*Math.PI/8,.26*r,.03)
        panel(point(a,.56*r,.018),point(b,.56*r,.018),spoke(b),spoke(a),j%2?0xc7ced3:0x272e36)
      }else panel(point(a,.62*r,.015),point(b,.62*r,.015),point(b,.26*r,.03),point(a,.26*r,.03),j%2?0xaaaead:0x495057)
      if(j%2===0)panel(point(a,.26*r,.03),point(b,.26*r,.03),point(2*b-a,.26*r,.03),point(a,0,.04),chrome)
    }
  }
  const oval=(x:number,y:number,z:number,rx:number,ry:number,col:number,light=0)=>{
    const pos=(j:number):Point=>[x+rx*Math.cos(j*Math.PI/5),y+Math.sign(z)*ry*Math.sin(j*Math.PI/5),z]
    for(let i=0;i<10;i+=2)panel(pos(i),pos(i+1),pos(i+2),[x,y,z],col,light)
  }
  const complete=()=>{
    const geometry=new T.BufferGeometry()
    geometry.setAttribute('position',new T.Float32BufferAttribute(positions,3))
    geometry.setAttribute('color',new T.Float32BufferAttribute(colors,3))
    geometry.setAttribute('finish',new T.Float32BufferAttribute(finish,2))
    geometry.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
    geometry.setIndex(index);geometry.computeVertexNormals()
    return geometry
  }
  return {panel,belt,end,side,wheel,oval,paint,trim,rubber,chrome,window,complete}
}

export function roadBody(kind:RoadVehicle,distant=false,route?:string){
  if(kind==='kia'||kind==='truck'||kind==='van')return commercialBody(kind,distant)
  const {panel,belt,end,side,wheel,oval,complete}=roadKit(distant,kind==='blue'||kind==='green')
  // Reflect +X trim with the triangle winding reversed on the passenger side.
  const pair=(a:Point,b:Point,c:Point,d:Point,color:number,lamp=0)=>{
    const flip=([x,y,z]:Point):Point=>[-x,y,z]
    panel(a,b,c,d,color,lamp)
    panel(flip(b),flip(a),flip(d),flip(c),color,lamp)
  }
  const arch=(x:number,z:number,r:number,width:number,color:number,n:number)=>{
    const rim=(i:number,e:number):Point=>[x,r+Math.sin(i*Math.PI/n)*e,z+Math.cos(i*Math.PI/n)*e]
    for(let i=0;i<n;i++)pair(rim(i,r),rim(i+1,r),rim(i+1,r+width),rim(i,r+width),color)
  }
  if(kind==='blue'||kind==='green'){
    // Roof battery fairing, paired curbside doors and black window band,
    // based on https://www.etnews.com/20220418000180
    const blue=kind==='blue',body=blue?0x185ec1:0x5eb430
    const number=route&&/^\d{3,4}$/.test(route)?route:''
    const blind=(face:number,y:number,width:number,height:number,z=0)=>{
      const front=face>5,edge=Math.abs(face)<2
      const label=(x:number,w:number,tile:number,light:number)=>{
        if(edge)side(face,z-Math.sign(face)*x,y,w,height,0xffffff,light,tile)
        else end(face,Math.sign(face)*x,y,w,height,0xffffff,light,tile)
      }
      if(distant)return
      if(!number){label(0,width,2,.61);return}
      const endpoints=front?routes.get(number):undefined
      const step=Math.min(height*.73,width/number.length)
      const left=endpoints!==undefined?-width/2:-step*number.length/2
      for(let j=0;j<number.length;j++)label(left+(j+.5)*step,step,32+Number(number[j]),1.34)
      if(endpoints!==undefined)label(step*number.length/2,width-number.length*step,42+endpoints,.93)
    }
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
      for(const axle of [-3.28,2.47])arch(1.254,axle,.53,.072,0x202228,12)
      // The lower windscreen corners taper into the blue/green cheek
      // panels. The black insert above each fog lamp wraps round the side.
      pair([.777,.424,5.43],[1.137,.424,5.43],[1.167,.932,5.418],[.684,.821,5.43],trim)
      pair([1.137,.424,5.43],[1.22,.5,5.258],[1.22,1.005,5.258],[1.167,.932,5.418],trim)
      pair([.677,1.123,5.445],[1.127,1.123,5.445],[1.127,1.696,5.41],[1.045,1.366,5.434],body)
      pair([.677,1.123,5.446],[.767,1.312,5.441],[1.04,1.458,5.426],[1.073,1.399,5.43],trim)
      pair([.854,.439,5.441],[.879,.439,5.441],[.635,.964,5.441],[.621,.964,5.441],0x233043)
      // Mirror housings have depth so the return face remains visible.
      pair([1.058,2.742,5.31],[1.392,2.742,5.465],[1.392,2.852,5.465],[1.058,2.852,5.31],trim)
      pair([1.29,2.173,5.494],[1.466,2.209,5.494],[1.466,2.735,5.494],[1.29,2.818,5.494],trim)
      pair([1.466,2.209,5.494],[1.466,2.236,5.32],[1.466,2.735,5.32],[1.466,2.735,5.494],trim)
      pair([1.466,2.236,5.32],[1.29,2.173,5.32],[1.29,2.818,5.32],[1.466,2.735,5.32],window)
      // Three-dimensional counter-rotating wiper arms over the glass.
      pair([.657,1.242,5.455],[.688,1.27,5.455],[.102,2.008,5.417],[.081,1.971,5.417],rubber)
      pair([.35,1.659,5.449],[.368,1.682,5.449],[.063,2.276,5.404],[.042,2.253,5.404],trim)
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
        for(const z of [-4.98,-2.55,1.37,4.89])side(1.247*s,z,.57,.13,.067,0xfba436,.63)
        for(const z of [-2.45,-1.28,1.34,3.35])side(1.246*s,z,.56,.022,.73,0x0d3669)
        for(let j=0;j<5;j++)side(s*1.246,-4.61,.64+j*.058,1.03,.031,trim)
        end(5.498,s*1.39,2.24,.14,.07,0xf7a532,.5)
        for(let j=0;j<7;j++)end(5.453,s*(.674+.068*j),1.035,.029,.025,0xf4f6f7,1.63)
        for(const y of [.59,.81]){
          const cx=(y<.7?.991:.924)*s
          oval(cx,y,5.45,.092,.092,0x737e88)
          oval(cx,y,5.46,.064,.064,0xf8f7e5,y<.7?1.52:.47)
        }
      }else end(5.44,.91*s,.56,.44,.13,0xf8f7e5,1.4)
      side(1.242*s,-3.64,1.02,3.04,.32,0xffffff,0,blue?3:4)
      if(!distant)side(1.242*s,2.72,2.27,1.2,.45,0x101817)
      blind(1.246*s,2.3,1.12,.4,2.72)
      side(1.24*s,0,.46,10.61,.085,0x262a2b)
      for(const z of [-3.28,2.47])wheel(s*1.27,z,.53)
      if(distant)end(5.44,.95*s,1.05,.46,.04,0xffe6b8,.8)
      end(-5.44,1.08*s,.57,.11,.63,0xec2221,.87)
      if(distant)side(s*1.39,5.37,2.22,.23,.47,trim)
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
    if(!distant){
      side(-1.279,4.48,2.648,.56,.141,0xffffff,.11,23)
      side(-1.279,.14,2.648,.56,.141,0xffffff,.11,6)
    }
    panel([-1.071,1.265,5.439],[1.071,1.265,5.439],[1.039,2.449,5.396],[-1.039,2.449,5.396],0xffffff,0,8)
    end(5.45,0,.81,.79,.17,0xffffff,0,blue?14:15)
    if(!distant){
      oval(0,1.003,5.46,.119,.058,chrome)
      oval(0,1.003,5.47,.092,.04,trim)
    }
    end(5.44,0,1.123,2,.15,0x111a23)
    end(5.443,0,2.418,2.05,.359,0x101817)
    blind(5.448,2.441,1.987,.302)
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
    end(-5.44,0,2.29,1.42,.37,0x101817)
    blind(-5.445,2.32,1.4,.31)
    for(const s of [-1,1])end(s*5.45,0,.51,.54,.199,0xffffff,0,12)
    for(let i=0;i<4;i++)end(-5.44,0,.86+i*.1,1.6,.047,trim)
  }else{
    // Lamp and body studies (not factory meshes)
    // https://www.hyundai.com/kr/ko/e/vehicles/sonata-taxi/intro
    // https://www.hyundai.com/kr/ko/e/vehicles/santafe/intro
    // https://commons.wikimedia.org/wiki/File:2014_Hyundai_Sonata_(YF)_LPi_Taxi_by_seoul.JPG
    const suv=kind==='suv',taxi=kind==='taxi'
    const h=suv?1.69:1.386,waist=suv?1.033:.866
    if(!distant){
      belt(trim,.118,.817,-2.13,2.14,.198,.867,-2.241,2.267,false)
      belt(paint,.198,.867,-2.241,2.267,.35,.928,-2.335,2.36,false)
      belt(paint,.35,.928,-2.335,2.36,.59,.941,-2.345,2.36,false)
    }else belt(paint,.149,.851,-2.23,2.19,.59,.941,-2.345,2.36)
    const shoulder=suv?.91:.715,crease=suv?.993:.812
    belt(paint,.59,.941,-2.345,2.36,shoulder,.928,-2.314,2.323,false)
    if(distant)belt(paint,shoulder,.928,-2.314,2.323,waist,.881,-2.18,1.36)
    else{
      belt(paint,shoulder,.928,-2.314,2.323,crease,.918,-2.29,1.91,false)
      belt(paint,crease,.918,-2.29,1.91,waist,.881,-2.18,1.36)
    }
    // Horizontal stations from the cowl to the roof crown. The side lights
    // end before the back glass: the sedan's C pillar widens into the deck.
    // y, half width, screen, hatch/deck, front and rear edges of side glass
    const cabin=suv?[
      [waist,.868,1.11,-2.163,.94,-1.94],
      [1.39,.818,.79,-2.13,.61,-1.93],
      [1.59,.763,.55,-2.09,.37,-1.88],
      [h,.71,.36,-2.03,.14,-1.76],
      [h+.064,.578,.17,-1.89,-.03,-1.62]
    ]:[
      [waist,.868,1.086,-1.986,.92,-1.41],
      [1.092,.827,.802,-1.683,.625,-1.515],
      [1.266,.765,.535,-1.335,.334,-1.19],
      [h,.666,.237,-.961,.041,-.818],
      [h+.067,.509,-.067,-.626,-.222,-.457]
    ]
    const sections=distant?[cabin[0],cabin[3],cabin[4]]:cabin
    const outline=([y,w,front,back,a,c]:number[]):Point[]=>{
      const pillar=-.21-.17*(y-waist)
      return [[w-.114,y,front],[w,y,front-.094],[w,y,a],
        [w,y,pillar+.05],[w,y,pillar-.05],[w,y,c],[w,y,back+.094],[w-.114,y,back]]
    }
    for(let j=1;j<sections.length;j++){
      const lo=outline(sections[j-1]),hi=outline(sections[j])
      const roof=j===sections.length-1
      const v=(y:number)=>.97-.94*(y-waist)/(h-waist)
      const bottom=v(lo[0][1]),top=roof?.03:v(hi[0][1])
      const flip=([x,y,z]:Point):Point=>[-x,y,z]
      for(const i of [0,7]){
        const a=lo[i],b=hi[i],col=roof?paint:window
        if(i===0)panel(flip(a),a,b,flip(b),col,0,0,bottom,top)
        else panel(a,flip(a),flip(b),b,col,0,0,bottom,top)
      }
      for(const i of roof?[0,1,6]:[0,1,2,3,4,5,6]){
        const next=roof&&i===1?6:i+1
        const col=roof?paint:i===2||i===4?window:i===3?trim:paint
        const a=lo[i],b=lo[next],c=hi[next],d=hi[i]
        panel(a,b,c,d,col,0,0,bottom,top)
        panel(flip(b),flip(a),flip(d),flip(c),col,0,0,bottom,top)
      }
      if(roof)for(const i of [0,1,6]){
        const a=hi[i],b=hi[i===1?6:i+1]
        panel(flip(a),a,b,flip(b),paint)
      }
    }
    if(!distant){
      if(suv){
        for(let j=1;j<cabin.length-1;j++){
          const [y,x]=cabin[j-1],[Y,X]=cabin[j]
          pair([x+.004,y,-1.13],[x+.004,y,-1.222],[X+.004,Y,-1.222],[X+.004,Y,-1.13],trim)
        }
        pair([.614,h+.009,.219],[.614,h+.009,-1.926],[.614,h+.102,-1.884],[.614,h+.102,.08],chrome)
        pair([.568,h+.102,.08],[.614,h+.102,.08],[.614,h+.102,-1.884],[.568,h+.102,-1.884],trim)
        end(-2.133,0,h-.042,1.48,.089,trim)
        end(-2.138,0,h-.026,.569,.034,0xc71c27,.57)
      }else{
        // Lip spoiler and lower recess on the boot.
        belt(paint,.824,.742,-2.263,-2.016,.884,.71,-2.302,-2.022)
        end(-2.348,0,.457,.792,.039,0x4d5152)
      }
      // Return each wheel lip into the shoulder instead of a flat arch decal.
      for(const z of [-1.46,1.44]){
        const r=suv?.38:.334
        const flare=(i:number,outer:boolean):Point=>{
          const t=i*Math.PI/12,size=outer?r+(suv?.075:.045):r+.01
          return [outer?.926:.962,r+Math.sin(t)*size,z+Math.cos(t)*size]
        }
        for(let i=0;i<12;i++)pair(flare(i,false),flare(i+1,false),flare(i+1,true),flare(i,true),suv?rubber:paint)
      }
      // Recessed door shut lines follow the side pressings.
      for(const z of [-.21,.93]){
        pair([.945,.354,z+.007],[.945,.354,z-.007],[.947,.59,z-.007],[.947,.59,z+.007],0x46494d)
        pair([.947,.59,z+.007],[.947,.59,z-.007],[.932,shoulder,z-.007],[.932,shoulder,z+.007],0x46494d)
        pair([.932,shoulder,z+.007],[.932,shoulder,z-.007],[.922,crease,z-.007],[.922,crease,z+.007],0x46494d)
        pair([.922,crease,z+.007],[.922,crease,z-.007],[.887,waist,z-.007],[.887,waist,z+.007],0x46494d)
      }
      pair([.886,waist-.009,1.046],[.886,waist-.009,suv?-2:-1.884],[.881,waist+.014,suv?-2:-1.884],[.881,waist+.014,1.046],chrome)
      pair([.84,waist+.011,.695],[1.044,waist+.048,.696],[1.064,waist+.156,.692],[.871,waist+.126,.696],paint)
      pair([1.044,waist+.048,.696],[1.044,waist+.048,.561],[1.064,waist+.156,.561],[1.064,waist+.156,.692],trim)
      pair([1.044,waist+.048,.561],[.866,waist+.048,.561],[.866,waist+.156,.561],[1.064,waist+.156,.561],window)
      pair([.871,waist+.126,.696],[1.064,waist+.156,.692],[1.064,waist+.156,.561],[.866,waist+.156,.561],paint)
      for(const s of [-1,1]){
        side(s*.944,0,.363,2.11,.021,suv?rubber:chrome)
        for(const z of [-1.09,-.018]){
          side(s*.928,z,waist-.139,.196,.045,trim)
          side(s*.934,z,waist-.125,.182,.031,chrome)
        }
        end(.723,s*.986,waist+.086,.147,.018,0xf6f4ea)
        if(suv)side(s*.949,.01,.188,2.22,.133,rubber)
      }
      const grille=suv?.72:.804
      panel([-grille,.214,2.356],[grille,.214,2.356],[.553,.538,2.373],[-.553,.538,2.373],0xffffff,0,18)
      // Hood press lines converge towards the lamps.
      const ridge=(y:number,z:number,x:number):Point[]=>[[x-.028,y,z],[x,y+.009,z],[x+.031,y,z]]
      const nose=ridge(shoulder,2.323,.645),mid=ridge(crease,1.91,.71),cowl=ridge(waist,1.36,.771)
      for(const [a,b] of [[nose,mid],[mid,cowl]])for(let i=0;i<2;i++)pair(a[i],a[i+1],b[i+1],b[i],paint)
      end(-2.353,0,.303,1.41,.037,trim)
      oval(0,suv?.839:.751,-2.337,.076,.037,chrome)
      oval(0,suv?.839:.751,-2.341,.057,.022,trim)
      end(-2.348,0,.557,1.69,.137,0x261d22)
      end(-2.374,0,.591,.883,.016,0x21232a)
      // Continue each lamp around the bumper bevel and onto the wing.
      const lens=(a:Point,b:Point,height:number,color:number,light=0,tip=height)=>{
        pair(a,b,[b[0],b[1]+tip,b[2]],[a[0],a[1]+height,a[2]],color,light)
      }
      lens([.94,.674,-1.883],[.956,.58,-2.198],.082,0x371724,0,.124)
      lens([.956,.58,-2.198],[.836,.55,-2.359],.124,0x371724)
      lens([.946,.711,-1.883],[.962,.622,-2.198],.024,0xe51c27,.72,.043)
      lens([.962,.622,-2.198],[.846,.6,-2.366],.043,0xe51c27,.72)
      if(!suv){
        lens([.845,.631,2.351],[.942,.665,2.189],.072,trim)
        lens([.942,.665,2.189],[.932,.736,1.825],.072,trim,0,.043)
        lens([.849,.657,2.357],[.948,.695,2.189],.028,0xf9f6ec,1.58)
        lens([.948,.695,2.189],[.936,.755,1.825],.028,0xf9f6ec,1.58,.016)
        pair([.472,.362,2.377],[.848,.44,2.365],[.858,.591,2.365],[.59,.578,2.374],trim)
        pair([.672,.264,2.357],[.836,.313,2.358],[.858,.591,2.365],[.826,.439,2.366],0x1e252e)
        pair([.572,.381,2.378],[.829,.453,2.369],[.831,.473,2.369],[.57,.403,2.378],chrome)
      }else{
        lens([.879,.612,2.351],[.944,.658,2.189],.27,trim,0,.219)
        lens([.944,.658,2.189],[.939,.82,2.039],.219,trim,0,.052)
        pair([.752,.245,2.362],[.835,.245,2.362],[.835,.538,2.364],[.752,.538,2.364],trim)
        end(2.359,0,.223,1.51,.038,chrome)
        end(-2.333,0,.753,.897,.041,chrome)
      }
    }
    for(const s of [-1,1]){
      for(const z of [-1.46,1.44])wheel(s*.951,z,suv?.38:.334,true)
      if(!distant)end(-2.346,s*.679,.297,.218,.044,0xa51d25,.41)
      if(suv){
        end(2.351,s*.714,.612,.331,.27,trim)
        for(const d of [-1,1])end(2.358,s*.714+d*.139,.656,.034,.166,0xf4f9ff,1.48)
        end(2.361,s*.714,.717,.31,.042,0xe6f3fc,1.46)
        end(-2.356,.65*s,.541,.462,.165,trim)
        for(const d of [-1,1])end(-2.372,s*.65+d*.195,.552,.055,.139,0xd61924,.78)
      }else{
        if(!distant){
          for(let j=0;j<3;j++){
            const z=2.381-.003*j,x=s*(.609+j*.079)
            end(z,x,.471,.074,.077,0x617484)
            end(z+.005,x,.484,.057,.047,0xfff6dd,1.02)
          }
          end(-2.37,.784*s,.518,.136,.038,0xd51629,.61)
        }
        end(-2.347,s*.823,.532,.059,.167,0xef1d29,.68)
      }
      end(-2.369,.644*s,.598,.455,.046,0xd51629,.69)
    }
    const lamp=suv?.717:.65,width=suv?1.097:1.735
    end(2.352,0,lamp-(suv?.085:.016),width,suv?.231:.074,suv?0xffffff:trim,0,suv?18:0)
    end(2.356,0,lamp+(suv?.012:.007),width,.028,0xf9f6ec,1.58)
    end(-2.357,0,.611,.91,.028,suv?trim:0xe51c27,suv?0:.74)
    for(const s of [-1,1])end(s*2.384,0,.365,.501,.126,0xffffff,0,taxi?13:11)
    if(taxi){
      for(const s of [-1,1])side(s*.95,.33,.419,.597,.145,0xffffff,0,22)
      belt(trim,h+.065,.314,-.41,-.137,h+.096,.302,-.399,-.14)
      belt(0xebeee3,h+.096,.302,-.399,-.14,h+.237,.247,-.37,-.178)
      end(-.406,0,h+.101,.511,.125,0xffffff,.62,5)
      panel([-.252,h+.101,-.128],[.252,h+.101,-.128],[.226,h+.227,-.16],[-.226,h+.227,-.16],0xffffff,.68,5)
      if(!distant)end(1.094,.451,waist+.007,.31,.098,0xffffff,1.01,7)
    }
  }
  return complete()
}
