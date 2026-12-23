import * as T from 'three'
import type {Surfaces} from './materials.ts'

// The terrain, the pavement and the road all pass under a street entrance, so
// no hole is cut for the stairs. One flat panel fills the mouth instead. Its
// shader follows the line of sight on into the stairwell below the street:
// steps, side walls, the lintel at the end of the opening, the ceiling behind
// it and the landing. Seen from any side the depth is that of the real shape.
export const stairwell='Stairwell',escalatorWell='Escalator well'
const steps=30
const run=.3
/** Every flight goes down 30 steps to a landing. The slope is that of the steps
 * at the kerb (.155 m rise). The number of steps and the length of the landing
 * are the same everywhere and are estimates. */
export const well={rise:.155,run,steps,depth:.155*steps,end:run*steps,landing:3.5,head:2.5}
const slope=well.rise/well.run
/** Height of the lintel. A short mouth keeps headroom over its last step. */
export const lintel=(length:number)=>Math.min(.75,Math.max(.2,length*slope-2.1))

// Side walls read from photographs by eye. Others have the pale stone that
// most entrances of the line have.
const walls:Record<string,number>={
  백석:0x74c0ca,마두:0x98a268,불광:0xb8a28c,안국:0x8d7f70,종로3가:0x95503c,경복궁:0x85827a,
  잠원:0xc8b57c,양재:0xc6b999,수서:0xb0a594,일원:0x9ea4aa,경찰병원:0xc6beb7,신사:0xb6b1a8
}
export const wellTint=(station:string,wall:string)=>walls[station]??(wall==='granite'?0xb3ada2:0xc2bdb1)

export type WellPart='wall'|'tread'|'riser'|'landing'|'end'|'lintel'|'ceiling'
/** The surface seen through the panel, the same calculation as in the shader.
 * x runs across from the middle, y up from the panel, z in from the first step.
 * `from` lies on the panel and `ray` points down. */
export function throughWell(from:T.Vector3,ray:T.Vector3,width:number,length:number){
  const {rise,run,steps,depth,end,landing}=well,o=from,d=ray,head=lintel(length)
  let t=1e9,part:WellPart='landing'
  const near=(q:number,p:WellPart)=>{if(q>=0&&q<t){t=q;part=p}}
  if(d.x)near((Math.sign(d.x)*width*.5-o.x)/d.x,'wall')
  const fall=d.y+d.z*slope
  if(fall<0){
    const z=o.z-o.z*slope/fall*d.z
    if(z<=end){
      const i=Math.min(steps-1,Math.max(0,Math.floor(z/run+1e-4)))
      const tread=-(i+1)*rise/d.y,back=d.z<0?(i*run-o.z)/d.z:1e9
      near(Math.min(tread,back),back<tread?'riser':'tread')
    }
  }
  if(o.z-depth/d.y*d.z>end)near(-depth/d.y,'landing')
  if(d.z>0){
    near((end+landing-o.z)/d.z,'end')
    const q=(length-o.z)/d.z
    if(d.y*q>-head)near(q,'lintel')
    else if(fall>0){
      const c=-(head+(o.z-length)*slope)/fall
      if(c>=q&&d.y*c>well.head-depth)near(c,'ceiling')
    }
  }
  return {t,part,at:o.clone().addScaledVector(d,t)}
}

const n=(v:number)=>v.toFixed(4)
function material(moving:boolean){
  const m=new T.MeshStandardMaterial({roughness:.82})
  m.customProgramCacheKey=()=>moving?escalatorWell:stairwell
  m.onBeforeCompile=shader=>{
    shader.vertexShader='varying vec4 vWell; varying vec3 vWellRay;\n'+shader.vertexShader.replace('#include <project_vertex>',`
      #include <project_vertex>
      vec3 wellSize=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz));
      vWell=vec4(position.x*wellSize.x,(position.z+.5)*wellSize.z,wellSize.xz);
      mat3 wellTurn=mat3(instanceMatrix[0].xyz/wellSize.x,instanceMatrix[1].xyz/wellSize.y,instanceMatrix[2].xyz/wellSize.z);
      // Work in view space. Map metres are too large for the distance to a step.
      vWellRay=(modelViewMatrix*instanceMatrix*vec4(position,1.)).xyz*(mat3(modelViewMatrix)*wellTurn);
    `)
    shader.fragmentShader='varying vec4 vWell; varying vec3 vWellRay;\n'+shader.fragmentShader
      .replace('#include <color_fragment>',`
        #include <color_fragment>
        vec3 wellGlow=vec3(0.);
        {
          vec3 o=vec3(vWell.x,0.,vWell.y),d=normalize(vWellRay);
          d.y=min(d.y,-.0005);
          float wide=vWell.z*.5,deep=vWell.w,slope=${n(slope)},t=1e9,part=0.;
          float head=min(.75,max(.2,deep*slope-2.1));
          if(abs(d.x)>1e-5)t=(sign(d.x)*wide-o.x)/d.x;
          float fall=d.y+d.z*slope;
          if(fall<0.){
            float z=o.z-o.z*slope/fall*d.z;
            if(z<=${n(well.end)}){
              float i=clamp(floor(z/${n(run)}+.0001),0.,${n(steps-1)});
              float tread=-(i+1.)*${n(well.rise)}/d.y,back=d.z<-1e-5?(i*${n(run)}-o.z)/d.z:1e9;
              float q=min(tread,back);
              if(q>=0.&&q<t){t=q;part=back<tread?2.:1.;}
            }
          }
          float q=-${n(well.depth)}/d.y;
          if(q<t&&o.z+d.z*q>${n(well.end)}){t=q;part=3.;}
          if(d.z>1e-5){
            q=(${n(well.end+well.landing)}-o.z)/d.z;
            if(q<t){t=q;part=4.;}
            q=(deep-o.z)/d.z;
            if(d.y*q>-head){if(q>=0.&&q<t){t=q;part=5.;}}
            else if(fall>0.){
              float c=-(head+(o.z-deep)*slope)/fall;
              if(c>=q&&c<t&&d.y*c>${n(well.head-well.depth)}){t=c;part=6.;}
            }
          }
          vec3 p=o+d*t;
          // Joints and step edges fade out before they become finer than a pixel.
          float reach=length(vWellRay)+t,fine=1.-smoothstep(7.,24.,reach);
          vec3 tint=diffuseColor.rgb,stone=${moving?'vec3(.055,.056,.058)':'vec3(.33,.325,.305)'},c=stone;
          float above=p.y+p.z*slope,covered=max(0.,p.z-deep);
          if(part<.5){
            vec2 g=abs(fract(vec2(p.z/.3,p.y/.2))-.5);
            float joint=max(smoothstep(.475,.495,g.x),smoothstep(.465,.49,g.y));
            ${moving?`c=above<.86?vec3(.3,.31,.315):above<.95?vec3(.012):tint*.6;`:`c=tint*(1.-.3*joint*fine);
            c*=mix(1.,.55,smoothstep(.16,.1,above));
            c=mix(c,vec3(.42,.43,.43),step(abs(above-.86),.024));
            c*=1.-.35*step(abs(above-.79),.026);`}
          }else if(part<1.5){
            // Nosing at the outer edge of each tread.
            float edge=fract(p.z/${n(run)}+.0001);
            ${moving?`c=mix(stone,vec3(.55,.36,.03),step(.9,edge)*fine);c*=1.-.35*step(.5,fract(p.x/.018))*fine;`
              :`c=mix(stone,vec3(.47,.46,.43),step(.72,edge)*(1.-step(.88,edge))*fine);`}
            c*=mix(1.,.72+.28*edge,fine);
          }else if(part<2.5)c=stone*.56;
          else if(part>3.5&&part<4.5)c=tint*.75;
          else if(part>4.5&&part<5.5){
            // Dark name board across the lower half of the lintel.
            float low=p.y+head;
            c=low<.06?vec3(.3):low<.36&&head>.5?vec3(.036,.034,.033):tint*.9;
          }else if(part>5.5){
            c=vec3(.2,.195,.18);
            float lamp=step(abs(p.x),wide*.42)*step(fract(p.z/1.9),.075);
            wellGlow+=vec3(.95,.97,.93)*lamp;
          }
          if(part>.5&&part<3.5)c*=.72+.28*smoothstep(0.,.35,wide-abs(p.x));
          float day=exp(.3*p.y-.55*covered);
          wellGlow+=c*vec3(.15,.148,.138);
          diffuseColor.rgb=c*day*.92;
        }
      `)
      .replace('#include <emissivemap_fragment>',`
        #include <emissivemap_fragment>
        totalEmissiveRadiance+=wellGlow;
      `)
  }
  return m
}

export function stairwellMaterials(kit:Surfaces){
  if(kit.has(stairwell))return
  kit.set(stairwell,material(false))
  kit.set(escalatorWell,material(true))
}
