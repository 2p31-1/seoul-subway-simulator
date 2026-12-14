import * as T from 'three'
import {canvasMap,type Surfaces} from './materials.ts'

// One draw per body type. Paint is the only part tinted per instance.
// UV tiles for the sign, plate, head and tail lamps share the paint shader.
const paint=-1,trim=0x19212b,rubber=0x191b20,chrome=0xbbc4ca,window=0x253948
export type RoadVehicle='sedan'|'suv'|'taxi'|'blue'|'green'
export function fleetMaterial(kit:Surfaces){
  const key='Seoul road vehicles'
  if(kit.has(key))return kit.material(key)
  const atlas=kit.keep(canvasMap(512,1024,c=>{
    c.fillStyle='white';c.fillRect(0,0,512,1024)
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
      lamp=finish.y;
    `)
    shader.fragmentShader='varying float lamp;\n'+shader.fragmentShader
      .replace('#include <emissivemap_fragment>', 'totalEmissiveRadiance+=diffuseColor.rgb*lamp;')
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
    color.setHex(col===paint?0xffffff:col)
    positions.push(...a,...b,...c,...d)
    for(let j=0;j<4;j++){
      const light=(j<2&&(col===paint||col===0x185ec1||col===0x5eb430))?.68:1
      colors.push(color.r*light,color.g*light,color.b*light)
      finish.push(col===paint?1:0,lamp)
      uv.push(j===0||j===3?.01:.99,1-(tile+(j<2?.97:.03))/16)
    }
    index.push(i,i+1,i+2,i,i+2,i+3)
  }
  // A tapered belt between rectangular cross sections. Roof and glass
  // follow the sloped A and C pillars, including the longer SUV hatch.
  const belt=(col:number,lo:number,w:number,b:number,f:number,hi:number,W=w,B=b,F=f)=>{
    panel([-w,lo,f],[w,lo,f],[W,hi,F],[-W,hi,F],col)
    panel([w,lo,b],[-w,lo,b],[-W,hi,B],[W,hi,B],col)
    panel([-w,lo,b],[-w,lo,f],[-W,hi,F],[-W,hi,B],col)
    panel([w,lo,f],[w,lo,b],[W,hi,B],[W,hi,F],col)
    panel([-W,hi,F],[W,hi,F],[W,hi,B],[-W,hi,B],col)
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
    const sign=Math.sign(x),n=12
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
    belt(trim,1.29,1.23,-5.42,5.42,2.92,1.2,-5.37,5.25)
    belt(body,2.92,1.21,-5.38,5.26,3.04,1.1,-5.28,5.13)
    belt(0xdbdbd5,3.04,1.07,-4.86,4.74,3.34,.94,-4.68,4.39)
    belt(0xb4bbc0,3.34,.8,-2.86,1.85,3.42)
    for(const s of [-1,1]){
      const n=distant?1:8
      for(let j=0;j<n;j++)side(1.235*s,-5.17+(j+.5)*10.24/n,1.42,10.24/n-.08,1.28,window)
      if(!distant){
        side(1.236*s,0,2.21,10.34,.034,trim)
        side(1.246*s,0,2.96,10.49,.093,0xf4f5f1)
        for(const z of [-4.98,-2.55,1.37,4.89])side(1.247*s,z,.57,.13,.067,0xfba436,.63)
        for(const z of [-2.45,-1.28,1.34,3.35])side(1.246*s,z,.56,.022,.73,0x0d3669)
        for(let j=0;j<5;j++)side(s*1.246,-4.61,.64+j*.058,1.03,.031,trim)
        // Convex mirror and mounting arm.
        panel([s*1.06,2.78,5.32],[s*1.39,2.78,5.46],[s*1.39,2.89,5.46],[s*1.06,2.89,5.32],trim)
        end(5.48,s*1.39,2.17,.18,.65,trim)
        end(5.49,s*1.39,2.24,.14,.07,0xf7a532,.5)
        end(5.44,.96*s,.46,.43,.51,trim)
        for(const y of [.59,.81]){
          oval(.98*s,y,5.45,.093,.093,chrome)
          oval(.98*s,y,5.46,.065,.065,0xf8f7e5,y<.7?1.5:.48)
        }
      }else end(5.44,.91*s,.56,.44,.13,0xf8f7e5,1.4)
      side(1.242*s,-3.64,1.02,3.04,.32,0xffffff,0,blue?3:4)
      side(1.242*s,2.72,2.3,1.12,.4,0xffffff,.93,blue?6:7)
      side(1.24*s,0,.46,10.61,.085,0x262a2b)
      for(const z of [-3.28,2.47])wheel(s*1.27,z,.53)
      end(5.44,.95*s,1.05,.46,.04,0xffe6b8,.8)
      end(-5.44,1.08*s,.57,.11,.63,0xec2221,.87)
      side(s*1.39,5.37,2.22,.23,.47,trim)
    }
    for(const z of [.14,4.48]){
      side(-1.25,z,.36,1.42,2.45,trim)
      for(const s of [-1,1])side(-1.261,z+s*.32,.59,.56,2.04,window)
      side(-1.27,z,.38,1.28,.07,chrome)
    }
    end(5.43,0,1.08,2.31,1.64,0xffffff,0,8)
    end(5.45,0,.81,.79,.17,0xffffff,0,blue?14:15)
    if(!distant){
      oval(0,1.003,5.46,.119,.058,chrome)
      oval(0,1.003,5.47,.092,.04,trim)
    }
    end(5.44,0,1.14,2,.18,0x111a23)
    end(5.45,0,2.34,2.16,.36,0xffffff,1.1,blue?1:2)
    end(-5.43,0,1.52,2.1,1.03,window)
    end(-5.44,0,2.32,1.4,.31,0xffffff,.91,blue?6:7)
    for(const s of [-1,1])end(s*5.45,0,.51,.54,.199,0xffffff,0,12)
    for(let i=0;i<4;i++)end(-5.44,0,.86+i*.1,1.6,.047,trim)
  }else{
    const suv=kind==='suv',taxi=kind==='taxi'
    const h=suv?1.69:1.43,rear=suv?-2.07:-1.08,hood=suv?1.12:1.03,waist=suv?1.03:.89
    if(!distant){
      // Radiused bumper, mirrors, and chrome detail below the windows.
      belt(0x282b2c,.13,.79,-2.17,2.19,.2,.84,-2.25,2.27)
      belt(paint,.19,.85,-2.26,2.29,.39,.94,-2.34,2.36)
      belt(paint,.39,.94,-2.34,2.36,.55,.94,-2.34,2.36)
      for(const s of [-1,1]){
        side(s*.94,.18,.618,2.26,.021,chrome)
        side(s*.914,-.03,waist-.017,2.35,.024,chrome)
        for(const z of [-1,-.17])side(s*.93,z,waist-.14,.14,.041,0xcacbcc)
        panel([s*.84,waist+.03,.73],[s*1.06,waist+.06,.74],[s*1.07,waist+.18,.74],[s*.89,waist+.17,.73],paint)
        side(s*1.06,.72,waist+.06,.16,.12,trim)
        end(2.372,s*.69,.542,.477,.151,trim)
        end(2.374,s*.9,.46,.068,.19,0xffbc6f,.74)
        end(2.373,s*.69,.303,.245,.041,chrome)
      }
      end(2.368,0,.221,1.23,.123,trim)
      end(2.379,0,.53,1.08,.019,chrome)
      end(-2.352,0,.54,1.07,.019,chrome)
    }else belt(paint,.19,.85,-2.26,2.29,.55,.94,-2.34,2.36)
    belt(paint,.55,.94,-2.34,2.36,waist,.91,-2.24,2.14)
    belt(window,waist,.89,suv?-2.22:-1.83,hood,h,.704,rear,.34)
    belt(paint,h,.718,rear,.36,h+.075,.67,rear+.14,.3)
    for(const s of [-1,1]){
      const x=s*.898,X=s*.721
      for(const [lower,upper] of [[hood,.34],[-.21,-.21],[suv?-2.2:-1.85,rear]])
        panel([x,waist,lower-.058],[x,waist,lower+.058],[X,h,upper+.051],[X,h,upper-.051],lower<0&&lower>-.5?trim:paint)
      for(const z of [-1.46,1.44])wheel(s*.952,z,suv?.38:.334)
      end(2.376,.69*s,.57,.42,.097,0xf8f6e5,1.35)
      end(-2.35,.64*s,.6,.55,.127,0xcf1024,1.1)
      side(s*.936,0,.51,2.13,.036,chrome)
    }
    end(2.375,0,.323,.93,.216,trim)
    for(const s of [-1,1])end(s*2.38,0,.37,.49,.126,0xffffff,0,taxi?13:11)
    if(taxi){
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
