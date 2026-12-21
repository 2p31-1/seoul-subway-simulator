import {
  DataTexture, DoubleSide, LinearFilter, LinearMipmapLinearFilter, MeshDepthMaterial, MeshStandardMaterial,
  Color, RepeatWrapping, Vector2, Vector4, type Texture
} from 'three'
import {atlasHeight} from './carriage-map.ts'
import {saloonProfile} from './saloon-profile.ts'
import type { Coatings } from './geometry'
import type { TrainSpec } from './fleet'

/** Four independent, train-scale material signals with mipmapped sampling. */
function makeGrain() {
  const size=256
  const bytes=new Uint8Array(size*size*4)
  let seed=10253
  const noise=()=>((seed=Math.imul(seed,1664525)+1013904223|0)>>>0)/4294967296
  for(let y=0;y<size;y++) {
    const stripe=120*(noise()-.5)
    for(let x=0;x<size;x++) {
      const i=4*(y*size+x)
      bytes[i]=noise()*255
      bytes[i+1]=128+stripe+noise()*115-57
      bytes[i+2]=noise()>.975 ? noise()*255:118+noise()*20
      bytes[i+3]=75+105*noise()+((x+y)%3===0?47:-24)
    }
  }
  const map=new DataTexture(bytes,size,size)
  map.wrapS=map.wrapT=RepeatWrapping
  map.magFilter=LinearFilter
  map.minFilter=LinearMipmapLinearFilter
  map.generateMipmaps=true
  map.needsUpdate=true
  return map
}
const varyings=`
  varying vec4 vRail;
  varying vec3 vCar;
  varying vec3 vCarEye;
  varying vec3 vCarNormal;
`
// Reuse exactly the same moving surface in the colour and shadow passes.
const motionUniforms=`
  attribute vec4 railFinish;
  attribute vec2 railSlide;
  uniform float railPlug;
  uniform vec2 railDoors;
  uniform vec4 railSize;
  uniform vec4 railMotion;
`
const deformation=`
  #include <begin_vertex>
  float travel=dot(railDoors,railSlide);
  if(railPlug>0.0){
    // The GTX plug leaf first swings clear of the car side, then slides
    // past the adjacent window. Both depth and colour use the same path.
    transformed.x+=sign(position.x)*.082*smoothstep(0.0,.17,abs(travel));
    travel=sign(travel)*railPlug*smoothstep(.17,1.0,abs(travel));
  }
  transformed.z += travel;
  if (railFinish.w == 9.0 || railFinish.w == 12.0) {
    float direction = railFinish.w == 12.0 ? -1.0 : 1.0;
    float pendulum = clamp(railSize.y+1.884-position.y,0.0,.35);
    float lateral = sin(railMotion.x*4.1+position.z*.43*direction)*railMotion.z;
    transformed.z += direction * pendulum * (railMotion.y+.12*lateral);
    transformed.x += direction * pendulum * lateral;
  }
`
const textureLayer=`
  // Woven moquette, speckled vinyl, bare brushed metal and lacquer.
  float coat = vRail.w;
  float micro = 0.0;
  float deckGlow = 0.0;
  float lumen = vRail.z;
  float vHeight = vCar.y - railSize.y;
  vec3 eye = normalize(vCarEye);
  // Finish the outer shell independently of the cab/interior profile.
  // Local coordinates stay fixed on moving door leaves.
  bool seoulSkin=railSeoul && lumen<.13 && (abs(vCar.x)>railSize.x-.047 ||
    vHeight<-.225 || vCar.y>railSize.w-.23 || vCar.z<.58-railSize.z);
  float detail=1.-smoothstep(256.,1600.,dot(vCarEye,vCarEye));
  bool nearSkin=seoulSkin && detail>0.;
  float sheetSlope=0.0;
  float wash=0.0;
  bool sidePanel=seoulSkin && abs(vCar.x)>railSize.x-.047 && abs(vCarNormal.x)>.84
                 && vHeight>-.225 && vCar.y<railSize.w-.23;
  bool roofPanel=seoulSkin && vCar.y>railSize.w-.23 && vCar.z>.58-railSize.z;
  bool pilot=seoulSkin && vCar.z<.58-railSize.z && vHeight<.54;
  if (coat > 0.5) {
    vec2 plane = vec2(vCar.z+vCar.x, vHeight);
    if(coat<2.5) {
      // Keep brush marks longitudinal on horizontal panels. On a rounded
      // nose, adding x and z would collapse the grain on one shoulder.
      if(seoulSkin){
        vec3 axis=abs(vCarNormal);
        plane=axis.y>max(axis.x,axis.z)?vCar.zx:vec2(axis.x>axis.z?vCar.z:vCar.x,vHeight);
      }
      vec2 grain = texture2D(railNoise, plane * (seoulSkin?vec2(.18,.89):vec2(.40,2.45))).rg - 0.5;
      micro = grain.x * .042 + grain.y * .18;
      diffuseColor.rgb *= 1.0 + micro*(coat>1.5?.84:.30);
      if(nearSkin && (sidePanel||roofPanel||pilot)){
        vec3 streak=texture2D(railNoise,plane*(roofPanel?vec2(.042,.127):vec2(.159,.012))).rga-.5;
        float brushed=step(1.5,coat);
        if(roofPanel){
          // Streaks from airborne brake and collector dust, concentrated
          // at the gutters. The HVAC shrouds stand clear of the gutters.
          float gutter=smoothstep(.56,.99,abs(vCar.x)/railSize.x);
          wash=detail*clamp(.33+gutter*.53+.55*streak.r+.28*streak.b,.0,1.);
          if(railProfile==11.0)wash*=.64;
          diffuseColor.rgb*=mix(vec3(1.),vec3(.71,.63,.56),wash);
          micro+=wash*.19;
          // Longitudinal roof joints at the ends of the transverse straps.
          // Keep HVAC housings and the front cap free of the joints.
          if(railProfile>=7.0&&vCar.y<railSize.w+.001&&abs(vCarNormal.y)>.72){
            float edge=abs(abs(abs(vCar.x)-.69)-.385);
            float line=1.-smoothstep(.004,.016,edge);
            float lip=1.-smoothstep(.003,.012,abs(edge-.021));
            diffuseColor.rgb*=1.+(.092*lip-.39*line)*detail;
          }
        }else if(pilot){
          float low=1.-smoothstep(-.70,.37,vHeight);
          wash=low*detail*clamp(.47+.65*streak.r+.54*streak.b,.0,1.);
          diffuseColor.rgb*=mix(vec3(1.),vec3(.76,.675,.58),wash);
          micro+=wash*.21;
        }else{
          float sill=1.-smoothstep(-.20,.51,vHeight);
          float runoff=(1.-smoothstep(.18,.84,abs(vHeight-.79)))*smoothstep(.04,.47,streak.r);
          wash=detail*clamp(.64*sill+.21*runoff+.19*streak.b,.0,1.);
          diffuseColor.rgb*=mix(vec3(1.),vec3(.85,.79,.71),wash);
          // Horizontal polishing marks and small differences in pressing
          // angle spread the specular return on bare stainless steel.
          float polish=detail*(.059+.139*brushed);
          float ripple=texture2D(railNoise,plane*vec2(.004,.021)).r-.5;
          sheetSlope=polish*(.41*ripple+.087*streak.g+.23*grain.y);
          diffuseColor.rgb*=1.+polish*(.33*streak.r+.82*grain.y+.29*ripple);
          micro+=.124*wash+polish*(.36*grain.y+.12*streak.r);
        }
      }
      // Slight rail-dust patina along the bottom sill.
      if (vHeight<.3) diffuseColor.rgb *= 0.9+smoothstep(-.18,.22,vHeight)*.10;
    } else if(coat<3.5) {
      vec2 seatUV = vec2(vCar.z, vHeight+abs(vCar.x));
      vec4 tex = texture2D(railNoise,seatUV*1.52)-0.5;
      float fleck = texture2D(railNoise, seatUV*.30).r-.5;
      float weave = texture2D(railNoise, seatUV*.65).a-.5;
      micro = .36*tex.a+.27*tex.r;
      diffuseColor.rgb *= 1.0+micro+.29*fleck+.40*weave;
      // Moquette patterns are sampled in physical millimetres. Reduce their
      // contrast before they slip below the pixel footprint on distant seats.
      vec2 texel=seatUV*vec2(110.0,138.0);
      float visibility=1.0-smoothstep(.11,.67,max(fwidth(texel.x),fwidth(texel.y)));
      float motif=0.0;
      if(railCloth>3.5) {
        // Pale broken loops in the blue moquette. Stagger successive rows
        // and fade out the weave before it aliases down the aisle.
        vec2 uv=vec2(vCar.z,vHeight-abs(vCar.x))*vec2(15.3,17.2);
        float fade=1.-smoothstep(.1,.49,max(fwidth(uv.x),fwidth(uv.y)));
        uv.x+=mod(floor(uv.y),2.)*.5;
        vec2 roll=texture2D(railNoise,(floor(uv)+.5)/256.).ra-.5;
        vec2 p=fract(uv)-.5;
        p.x+=p.y*.28+.038*roll.y;
        float stitch=1.-smoothstep(.033,.079,abs(length(p*vec2(1.22,1.))-.18));
        stitch*=smoothstep(-.13,-.04,p.x+p.y*(.5+roll.x));
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.59,.81,.93),stitch*fade*(.56+.20*roll.y+.16*micro));
      } else if(railCloth<.5){
        float tuft=texture2D(railNoise,seatUV*vec2(.12,.22)).r;
        // Ginza's warm flecked pile uses short, multidirectional yarns.
        motif=.28*(tuft-.5)+.19*(weave+fleck);
        diffuseColor.g*=.73+.29*tuft;
        diffuseColor.b*=.88;
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(1.,.847,.612),.029+.044*tuft);
      } else if(railCloth<1.5) {
        motif=.38*(float(abs(fract(texel.x*.4)-.5)<.23)-.48);
      } else if(railCloth<2.5) {
        vec2 pp=fract(texel*vec2(.78,.67)+sin(seatUV.y*22.0)*.16)-.5;
        motif=(1.0-smoothstep(.09,.22,length(pp)))*.78-.087;
      } else {
        vec2 pp=fract(texel*vec2(.37,.57))-.5;
        motif=.46*(1.0-smoothstep(.055,.15,abs(abs(pp.x)-abs(pp.y))))-.175;
      }
      diffuseColor.rgb*=1.0+motif*visibility;
      if(railProfile==2.0 && vHeight>.395 && diffuseColor.r>diffuseColor.g*1.55) {
        // Dark selvedges fade continuously into the crimson backrest.
        float start=railBays.x+railBays.z+.111;
        float edge=abs(fract((vCar.z-start)/railPitch)-.50)*2.0;
        float jacquard=sin(seatUV.y*388.0+edge*8.0)*visibility;
        float fade=(1.0-smoothstep(.25,.965,edge+.061*jacquard))*
                    (1.0-smoothstep(.704,.813,vHeight));
        diffuseColor.rgb=mix(vec3(.020,.017,.023)*(1.0+micro),diffuseColor.rgb*.82,.055+.945*fade);
      }
      if(railProfile==3.0) {
        float grey=dot(diffuseColor.rgb,vec3(.23,.60,.17));
        float panel=texture2D(railNoise,seatUV*vec2(.086,.043)).g-.50;
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(grey),.48)*(1.0+.53*panel);
      }
      float distanceToWall=railSize.x-abs(vCar.x);
      float crease=smoothstep(.0,.078,abs(vHeight-.44)+abs(distanceToWall-.242));
      diffuseColor.rgb*=.42+.58*crease;
      diffuseColor.rgb*=1.0-.31*(1.0-smoothstep(.391,.445,vHeight));
    } else if(coat<4.5) {
      vec4 marks = texture2D(railNoise, vCar.xz*1.64)-0.5;
      float grains = texture2D(railNoise, vCar.xz*.72).b-.5;
      float uneven = texture2D(railNoise, vCar.xz*.087).r-.5;
      float gap = abs(vCar.x);
      float ao = 1.0-.63*smoothstep(railSize.x-.77,railSize.x-.08,gap);
      micro = marks.r*.19;
      diffuseColor.rgb *= ao*(1.0+marks.b*1.04+grains*.73+micro+uneven*.054);
      diffuseColor.rgb += max(0.0,marks.b-.10)*.35;
      // Local planar projection of the ceiling light diffusers in polished linoleum.
      float hit = abs(vCar.x - vCarEye.x * 2.10 / max(vCarEye.y,.01));
      float blur=.205+.225*(1.0-abs(eye.y));
      float dist=abs(hit-.57+marks.r*.038+uneven*.055);
      float line=1.0-smoothstep(.018,blur,dist);
      float wide=1.0-smoothstep(.04,blur+.74,dist);
      float stripZ=vCar.z-vCarEye.z*2.10/max(vCarEye.y,.01);
      float joins=.56+.44*smoothstep(.008,.125,abs(fract(stripZ/2.18)-.5));
      float wet=railProfile==4.0?1.16:railProfile==1.0?.98:.71;
      deckGlow=ao*(.046*wide+wet*joins*line*(.042+.143*pow(1.0-abs(eye.y),2.0)))*(1.0+.25*uneven);
      if(railFloor.x<0.0){
        // Matte, mottled floor of GTX-A. Reuse the filtered grain texture
        // at five scales to retain the larger flakes at aisle distance.
        float cloud=texture2D(railNoise,vCar.xz*.021).r-.5;
        float mottling=texture2D(railNoise,vCar.xz*.069).r-.5;
        float chips=texture2D(railNoise,vCar.xz*.22).r-.5;
        diffuseColor.rgb*=1.0+.135*cloud+.278*mottling+.361*chips;
        deckGlow*=.075;
      }else if(railFloor.x>0.0){
        // A shinier centre path on the older linoleum. Each light fades at
        // its actual end cap and fades to an average beyond pixel resolution.
        float stripPhase=stripZ/railFloor.y;
        float visible=1.0-smoothstep(.06,.53,fwidth(stripPhase));
        float joint=smoothstep(.027,.097,abs(fract(stripPhase)-.5));
        float sharp=1.0-smoothstep(.027,.121+abs(eye.x)*.11,dist);
        float fresnel=1.0-abs(eye.y);
        float fleck=1.0+.33*uneven+.24*marks.r;
        deckGlow+=ao*sharp*railFloor.x*mix(.84,joint,visible)*fleck*
          (.031+.254*fresnel*fresnel)*step(.02,vCarEye.y);
      }
    } else if(coat<5.5) {
      float wood=texture2D(railNoise,vec2(vHeight*.15,vCar.x*1.87)).g-.5;
      float grain=texture2D(railNoise,vec2(vHeight*.03,vCar.x*.22)).g-.5;
      diffuseColor.rgb*=1.09+.33*wood+.32*grain;
    } else if(coat<7.5){
      vec2 sampleUV = vCar.xy + vCar.z*vec2(.713,.587);
      vec4 powder = texture2D(railNoise,sampleUV*4.65)-.5;
      float wear = texture2D(railNoise,sampleUV*.31).r-.5;
      micro = .25*powder.r+.11*powder.a+.044*wear;
      diffuseColor.rgb *= 1.0+micro+.065*wear;
      diffuseColor.rgb += max(0.0,powder.b-.24)*.055;
    } else if(coat>15.5) {
      // Seoul's rolled door sheets. vCar is deliberately sampled before
      // the sliding transform. Fade out fine etching at grazing angles.
      bool flower=coat>16.5;
      vec2 cell=vec2(vCar.z,vHeight)*(flower?12.0:24.0);
      vec2 span=fwidth(cell);
      float fade=1.0-smoothstep(.10,.48,max(span.x,span.y));
      if(flower)cell.x+=mod(floor(cell.y),2.0)*.5;
      vec2 p=fract(cell)-.5;
      float satin=0.;
      if(flower){
        vec2 petal=min(abs(p),vec2(abs(p.x-p.y),abs(p.x+p.y))*.7071);
        float edge=min(min(petal.x,petal.y),.5);
        float petalEdge=length(vec2(edge*1.44,length(p)-.248));
        satin=1.-smoothstep(.094,.125,petalEdge);
        satin=max(satin,1.-smoothstep(.047,.063,length(p)));
      }else{
        vec2 a=abs(p);
        float crossbar=max(a.x,a.y)-.11;
        float corner=abs(max(a.x,a.y)-.31);
        satin=1.-smoothstep(.018,.054,min(abs(crossbar),corner));
      }
      vec2 grain=texture2D(railNoise,vec2(vCar.z*.56,vHeight*2.7)).rg-.5;
      micro=grain.y*.093+satin*fade*.13;
      diffuseColor.rgb*=.865+.16*grain.x+fade*(satin-.18)*.44;
    } else if(coat>14.5){
      vec2 coords=vCar.xy+vec2(vCar.z,vCar.z*.26);
      vec2 resin=texture2D(railNoise,coords*vec2(1.12,1.54)).ra-.5;
      micro=.083*resin.x+.042*resin.y;
      diffuseColor.rgb*=1.0+.204*micro;
    }
  }
  // Wheel treads polish against the running rail. The cast bogie frame
  // and equipment cases around them instead pick up warm, gritty dust.
  bool underframe=seoulSkin && vHeight<-.225 && vCar.z>.62-railSize.z;
  if(underframe&&nearSkin){
    // The chrome running band and the exposed edge of the wheel web are
    // machined surfaces. The web is 70 mm outboard of the wheel centre.
    float rim=(1.-smoothstep(.003,.012,abs(abs(vCar.x)-.8185)))*step(.5,vRail.y)*step(.97,abs(vCarNormal.x));
    float tread=max(.68*rim,step(.80,vRail.y));
    vec3 grime=texture2D(railNoise,(vCar.zy+vCar.x*vec2(.28,.72))*vec2(.095,.13)).rga;
    wash=detail*(1.-tread)*clamp(.14+.58*grime.r+.27*grime.b-.36*abs(vCarNormal.y),0.,1.);
    vec3 dust=railProfile==11.0?vec3(.095,.083,.073):vec3(.126,.107,.091);
    diffuseColor.rgb=mix(diffuseColor.rgb,dust,wash*.39);
    diffuseColor.rgb*=1.+.14*detail*(grime.g-.5);
    diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.26,.244,.225),tread*.63*detail);
    micro+=wash*.29;
  }
  float roughnessFactor=clamp(vRail.x+micro, .07, 1.0);
  float metalnessFactor=vRail.y;
`
const shading=`
  vec3 localEye=normalize(vCarEye);
  vec3 localN=normalize(vCarNormal);
  if(dot(localEye,localN)<0.0) localN=-localN;
  vec3 bounce=reflect(-localEye,localN);
  vec3 warm=vec3(1.0,.962,.923);
  float gap=railSize.x-abs(vCar.x);
  float atDoor=abs(mod(vCar.z-railBays.x+.5*railBays.y,railBays.y)-.5*railBays.y);
  float seatShadow=smoothstep(railBays.z-.02,railBays.z+.27,atDoor);
  float cabinY=vCar.y-railSize.y;
  if(abs(coat-14.0)<.25){
    // The existing optical group carries both the white beam and the
    // simulator's softer amber fog beam. Leave a dark reflector when off.
    vec3 beam=warm*lumen*railHeadlamps.x;
    // Cap the auxiliary beam so even high-output LED clusters retain colour.
    beam+=vec3(1.,.67,.29)*min(1.38,.56*lumen)*railHeadlamps.y;
    outgoingLight=outgoingLight*.16+diffuseColor.rgb*beam;
  } else if(abs(coat-8.0)<.25 || abs(coat-10.0)<.25) {
    float door=(vCar.x<0.0)!=(coat>9.5)?railDoors.x:railDoors.y;
    float closing=step(.01,door)*step(door,.985);
    float on=step(.01,door)*(1.0-closing*.81*step(0.0,sin(railMotion.x*18.85)));
    vec3 signal=diffuseColor.g<.047?vec3(3.1,.071,.039):vec3(3.1,.45,.034);
    outgoingLight=mix(vec3(.046,.019,.011),signal,on);
  } else if(lumen > 1.85) {
    outgoingLight += warm*diffuseColor.rgb*lumen;
  } else if(lumen > .13) {
    // Local area lights, not the sun, determine most of the interior exposure.
    // Direct and indirect scene light can still fall across the saloon.
    vec3 nLight=vec3(.57-vCar.x,2.105-cabinY,.12);
    vec3 fLight=vec3(-.57-vCar.x,2.105-cabinY,-.12);
    float l1=max(0.0,dot(normalize(nLight),localN));
    float l2=max(0.0,dot(normalize(fLight),localN));
    float diff=l1/(1.0+.19*dot(nLight,nLight))+l2/(1.0+.19*dot(fLight,fLight));
    float lamps=.998+.036*cos(2.88*vCar.z)+.016*sin(vCar.z*1.011);
    float occ=.40+.60*smoothstep(-.09,.27,gap);
    occ=mix(occ,1.0,smoothstep(.76,1.20,cabinY));
    occ*=1.0-.57*(1.0-smoothstep(.24,.78,gap))*seatShadow*(1.0-smoothstep(.03,.42,cabinY));
    occ*=1.0-.30*(1.0-smoothstep(0.0,.35,abs(cabinY-1.76)))*smoothstep(.48,1.11,abs(vCar.x));
    occ*=1.0-.28*(1.0-smoothstep(.0,.058,abs(cabinY-.824)))*smoothstep(.48,1.11,abs(vCar.x));
    occ*=1.0-.35*(1.0-smoothstep(.0,.093,abs(atDoor-railBays.z-.108)))*smoothstep(.6,1.16,abs(vCar.x));
    float ceiling=smoothstep(1.81,2.16,cabinY);
    float aisles=.92+.08*cos((abs(vCar.x)-.57)*8.0);
    // Pale wall panels and light coves feed soft light back into the saloon.
    // Avoid raising the exposure of the cab, emissive signs or the exterior.
    float pale=smoothstep(.28,.72,dot(diffuseColor.rgb,vec3(.24,.62,.14)));
    float returnLight=(railProfile==1.0?.23:.132)*pale*smoothstep(.45,.65,lumen);
    float lightEnergy=lumen*(.486+.51*diff+.49*ceiling+returnLight)*lamps*aisles;
    float down=1.0-.29*smoothstep(.0,.96,-localN.y);
    vec3 indoors=diffuseColor.rgb*warm*lightEnergy*down;
    if(lumen<.40)indoors*=.50;
    float rim=clamp(1.0-dot(localN,localEye),0.0,1.0);
    if(coat>2.5 && coat<3.5){
      // Grazing sheen is desaturated and subtle on the upright velvet pile.
      float softness=pow(rim,2.5)*.058+.005;
      indoors+=mix(warm,diffuseColor.rgb,.37)*softness*down;
    }
    if(coat>14.5 || abs(coat-9.0)<.1 || abs(coat-12.0)<.1){
      float diffuser=pow(max(0.0,bounce.y),5.5);
      float edge=.022+.075*pow(rim,3.2);
      float strip=1.0-smoothstep(.025,.20,abs(bounce.y-.61));
      indoors+=warm*(edge+.041*strip+.11*diffuser);
      if(coat>14.5)indoors+=vec3(.037,.032,.027)*smoothstep(1.20,1.94,cabinY);
    }
    // Brushed rails see a compressed view of the windows, lights and lower seats.
    if(metalnessFactor>.6){
      float bar=smoothstep(.69,.957,bounce.y);
      float bandAngle=bounce.z*.67+bounce.x*.65+.028*cos(vCar.z*3.11);
      float blur=clamp(fwidth(bandAngle),.01,.85);
      float railBands=1.0-smoothstep(.016,.115+blur*.29,abs(bandAngle-.453));
      float windowBand=1.0-smoothstep(.095,.45,abs(bounce.y-.08));
      float downGlow=1.0-smoothstep(.025,.31,abs(bandAngle+.50));
      float chromeLight=.052+.24*(1.0-windowBand)+1.08*railBands+1.03*bar+.122*downGlow;
      chromeLight=mix(chromeLight,.355,smoothstep(.26,.72,blur));
      // Satin door sheets and the broad pressed bench have diffuse
      // reflections, unlike polished rail tubes of the same alloy.
      if(coat>15.5)chromeLight=mix(chromeLight,.83,.78);
      else if(railSeoul&&vRail.x>.35&&lumen>.5)chromeLight=mix(chromeLight,.73,.53);
      indoors=diffuseColor.rgb*vec3(.953,.974,1.0)*chromeLight+railSeat*.043*downGlow;
    }
    float attenuation=lumen<.40?.305:.162;
    outgoingLight=occ*(indoors+totalDiffuse*attenuation+totalSpecular*.395);
    if(coat>5.5&&coat<7.5){
      float dashboard=smoothstep(railSize.z-1.25,railSize.z-.31,-vCar.z);
      float hood=1.0-.57*smoothstep(.84,1.11,cabinY)*dashboard;
      vec3 grazing=vec3(.017,.021,.022)*pow(1.0-max(0.0,dot(localEye,localN)),3.0);
      outgoingLight=outgoingLight*hood+grazing;
      if(railProfile==6.0 && dashboard>.05) {
        // Within the dark painted control desk the overhead tubes produce
        // narrow, angle-dependent reflections on rounded edges and switches.
        float lightPos=vCar.x+bounce.x*(2.08-cabinY)/max(.13,bounce.y);
        float track=abs(abs(lightPos)-.57);
        float stripe=1.0-smoothstep(.022,.095+min(.1,fwidth(lightPos)),track);
        float gloss=(.004+.034*stripe+.011*pow(rim,2.0))*smoothstep(.05,.62,bounce.y);
        outgoingLight+=dashboard*(vec3(.95,.97,.91)*gloss+diffuseColor.rgb*.23);
      }
    }
    if(coat>3.5&&coat<4.5){
      float horizon=1.0-abs(localEye.y);
      float trace=1.0-smoothstep(.22,.75,abs(abs(vCar.x)-.565));
      outgoingLight+=(.016+.056*horizon*horizon)*warm*occ*trace;
      outgoingLight+=railSeat*.026*trace*seatShadow*occ;
    }
    outgoingLight+=deckGlow*warm;
  } else {
    float dust=1.0-smoothstep(-.50,-.10,cabinY);
    // The exposed pilot and coupler are ahead of the floor, so they receive
    // more sky and rail-bed bounce than the underfloor traction equipment.
    bool korailEnd=railCloth==4.0 && vCar.z<.58-railSize.z;
    float under=1.0-(korailEnd?.24:underframe?.4:.65)*dust;
    float horizon=smoothstep(.04,.74,abs(localN.x));
    float skirt=.82+.18*smoothstep(-.24,.51,cabinY);
    outgoingLight=outgoingLight*under*skirt+diffuseColor.rgb*lumen*.65;
    if(korailEnd){
      outgoingLight+=dust*diffuseColor.rgb*vec3(.125,.116,.099)*(.74+.25*localN.y);
      if(railProfile==9.0){
        float brow=smoothstep(3.21,3.71,vCar.y+.12*abs(vCar.x));
        outgoingLight*=mix(vec3(1.0),vec3(.82,.736,.636),brow);
      }
    }
    // Gentle longitudinal reflection falloff and panel ribbing on unpainted metal.
    if(metalnessFactor>.5&&!railSeoul){
      outgoingLight*=mix(.93,.68,horizon);
      outgoingLight*=1.0+.059*cos(vCar.y*22.0)+.032*sin(11.0*vCar.z);
    }else if(coat>.5 && coat<1.5&&!railSeoul){
      outgoingLight*=.89+.055*sin(10.0*vCar.y+1.9*vCar.z);
    }
    if(seoulSkin&&coat>.5&&coat<2.5){
      // A rolled panel has a much broader sky return than a polished trim
      // strip. Use the actual scene lights to fade it in tunnels and at night.
      float daylight=1.;
      #if NUM_HEMI_LIGHTS > 0
        daylight=smoothstep(.48,1.,hemisphereLights[0].skyColor.g);
      #endif
      float reflected=bounce.y+sheetSlope*1.45;
      float sky=smoothstep(-.13,.28,reflected);
      float fresnel=1.-clamp(dot(localEye,localN),0.,1.);
      fresnel=.17+.83*fresnel*fresnel;
      vec3 warmRail=vec3(.121,.094,.068);
      vec3 coolSky=vec3(.172,.242,.324);
      vec3 fill=mix(warmRail,coolSky,sky)*daylight;
      if(sidePanel){
        float metallic=step(1.5,coat);
        float field=1.-smoothstep(.025,.31,abs(reflected-.125));
        // The broad return from the rail bed is visible on bare stainless
        // doors even face-on. Let the relief of the pressed sheet break it up.
        float brushed=metallic*smoothstep(.12,.37,min(diffuseColor.r,min(diffuseColor.g,diffuseColor.b)));
        outgoingLight+=fill*(fresnel*(.29+.38*metallic+.37*field)+.29*brushed)*(1.-.67*wash);
        // The long highlight near the eaves follows the bent panel, while
        // the lower reflection moves across the door insets with the eye.
        float seam=1.-smoothstep(.008,.093,abs(cabinY-2.187+.047*bounce.y));
        float lit=1.-smoothstep(.04,.49,abs(vCar.y+reflected*2.6/(abs(bounce.x)+.2)-4.16));
        outgoingLight+=vec3(.088,.101,.114)*fresnel*(seam+.77*lit)*(.38+.62*daylight);
      }else if(underframe){
        outgoingLight+=diffuseColor.rgb*warm*(.04+daylight*.16)*(.59+.41*localN.y);
      }else if(roofPanel){
        outgoingLight+=fill*(.21-.17*wash);
      }else{
        outgoingLight+=fill*fresnel*(.16+.18*sky);
        if(pilot)outgoingLight+=vec3(.031,.024,.017)*wash*(.26+.74*daylight);
      }
    }else if(!railSeoul && coat>.5 && coat<2.5){
      // Large soft reflections of the station light channels on the enamel and
      // aluminium. Their parallax follows the car's longitudinal displacement.
      float ph=abs(bounce.x)+.19;
      float yHit=vCar.y+bounce.y*2.7/ph;
      float zHit=vCar.z+bounce.z*2.7/ph-railBays.w;
      float ledBand=1.0-smoothstep(.021,.22,abs(yHit-3.86));
      float trimBand=1.0-smoothstep(.12,1.19,abs(yHit-3.66));
      float pillar=1.0-smoothstep(.05,.19,abs(fract(zHit/5.4)-.5));
      float glaze=.165+pow(clamp(1.0-dot(localN,localEye),.0,1.0),3.0);
      vec3 specColor=mix(vec3(1.0),diffuseColor.rgb,.18)*vec3(.90,.963,1.0);
      float strength=clamp(.22+dot(totalDiffuse,vec3(.22,.56,.22))*1.08,.22,1.0);
      float trimSpark=1.0-smoothstep(.017,.115,abs(cabinY-2.126+.047*bounce.x));
      outgoingLight+=strength*glaze*(.092*trimBand+.32*ledBand+.18*trimSpark)*specColor*(1.0-.65*pillar);
      // Low-clearance car roofs carry flush service covers and their seals.
      if((railProfile==1.0||railProfile==2.0)&&vCar.y>railSize.w-.157&&abs(localN.y)>.52){
        float stripe=1.0-smoothstep(.776,.804,abs(vCar.x));
        float u=abs(vCar.x);
        float v=abs(mod(vCar.z+1.58,3.16)-1.58);
        float hatch=max(u-.68,v-1.19);
        float seam=1.0-smoothstep(.005,.023,abs(hatch));
        float zone=smoothstep(.63,.75,v)*(1.0-smoothstep(.88,1.04,v))*(1.0-smoothstep(.34,.51,u));
        float grille=zone*(.54+.36*cos(v*185.0));
        vec3 roof=mix(outgoingLight,vec3(dot(outgoingLight,vec3(.36,.53,.11))),.62);
        outgoingLight=mix(outgoingLight,roof*(.72-.31*seam-.33*grille+.085*step(hatch,.0)),stripe);
      }
    }
  }
`
// Without the mains only a few battery lamps light the saloon and the desk.
const blackout=`
  if(lumen>.13&&abs(coat-14.0)>.25&&railPower.x<1.0){
    float open=0.0;
    #if NUM_HEMI_LIGHTS > 0
      open=smoothstep(.2,1.0,hemisphereLights[0].skyColor.g);
    #endif
    float lampZ=abs(fract(vCar.z/7.2+.5)-.5)*7.2;
    float lampY=2.05-vCar.y+railSize.y;
    float reach=1.0/(1.0+1.5*lampZ*lampZ+.42*lampY*lampY);
    vec3 dim=outgoingLight*(.03+.17*open);
    dim+=diffuseColor.rgb*vec3(1.0,.39,.10)*reach*.46*railPower.y;
    if(lumen>1.85)dim=diffuseColor.rgb*(.02+.05*open)+vec3(1.5,.52,.12)*railPower.y*step(lampZ,.16)*step(1.6,vCar.y-railSize.y);
    outgoingLight=mix(dim,outgoingLight,railPower.x);
  }
`
const labels=`
  if(vRail.w>10.5 && gl_FrontFacing)discard;
  if(lumen>1.15) {
    outgoingLight=diffuseColor.rgb*1.22+totalSpecular*.047;
    if(railProfile==6.0&&vCar.z<1.05-railSize.z){
      vec3 eyeRay=normalize(vCarEye);
      vec3 r=reflect(-eyeRay,normalize(vCarNormal));
      float strip=1.0-smoothstep(.015,.18,abs(.313-r.x*.75-r.y*.47));
      outgoingLight+=vec3(.88,.89,.79)*(.004+.018*strip);
    }
  } else if(lumen>.35) {
    outgoingLight=diffuseColor.rgb*.575+totalDiffuse*.14+totalSpecular*.11;
  } else if(lumen>.18) {
    outgoingLight=diffuseColor.rgb*.118+totalDiffuse*.282+totalSpecular*.065;
  } else if(lumen>.13) {
    // Body number on the outer face of the windscreen, viewed from the cab.
    if(vCar.z<.58-railSize.z && vCarEye.z>0.0) discard;
    bool dark=railDarkText||vRail.w==6.0;
    if(dark ? diffuseColor.r>(railDarkText?.70:.35) : diffuseColor.r<.13) discard;
    if(railDarkText)outgoingLight=vec3(.011,.009,.008);
    else if(dark)outgoingLight=diffuseColor.rgb*.25+totalDiffuse*.29;
    else if(railCloth==4.0)outgoingLight=diffuseColor.rgb*.49+totalDiffuse*.42+totalSpecular*.16;
    else outgoingLight=diffuseColor.rgb*.31+totalDiffuse*.53+totalSpecular*.27;
  } else {
    outgoingLight=diffuseColor.rgb*.78+totalDiffuse*.43+totalSpecular*.17;
  }
  if(lumen>.18)outgoingLight*=mix(.035,1.0,railPower.x);
`
const glazing=`
  float daylight=1.0;
  #if NUM_HEMI_LIGHTS > 0
    daylight=smoothstep(.48,1.0,hemisphereLights[0].skyColor.g);
  #endif
  vec3 eye=normalize(vCarEye);
  vec3 n=normalize(vCarNormal);
  vec3 r=reflect(-eye,n);
  float graze=pow(max(0.0,1.0-abs(dot(n,eye))),3.0);
  vec3 camera=vCar+vCarEye;
  float outside=max(smoothstep(railSize.x-.06,railSize.x+.07,abs(camera.x)),smoothstep(railSize.z-.3,railSize.z,abs(camera.z)));
  bool windscreen=abs(n.z)>.6 && vCar.z<.63-railSize.z;
  float opacity=windscreen?.856:.604;
  float inside=windscreen?.026:.115;
  diffuseColor.a=clamp(mix(inside,opacity,outside)+graze*.40,0.0,.94);
  vec3 cold=vec3(.77,.895,1.0);
  vec3 reflection=(totalSpecular*.72+totalDiffuse*.235)*cold;
  float edge=abs(r.y);
  float lightline=1.0-smoothstep(.012,.132,abs(edge-.24));
  float repeatZ=vCar.z + r.z*.98/max(.19,abs(r.y)) - railBays.w;
  float panel=.27+.73*smoothstep(.038,.089,abs(fract(repeatZ/6.0)-.5));
  vec3 windowGlow=vec3(.010,.016,.023)+(.021+.059*lightline)*panel*cold;
  outgoingLight=reflection+mix(windowGlow*.38,windowGlow,outside)*(.39+.61*graze);
  // Light smears and slightly dusty glazing catch specular highlights.
  vec2 coord=railSeoul?(abs(n.x)>abs(n.z)?vCar.zy:vCar.xy):vec2(vCar.z+vCar.x,vCar.y);
  vec4 scratches=texture2D(railNoise,coord*1.23);
  float smudges=texture2D(railNoise,coord*vec2(.08,.026)).r;
  float soil=max(0.0,scratches.b-.562)+smoothstep(.53,.92,smudges)*.17;
  outgoingLight+=soil*vec3(.064,.067,.068);
  diffuseColor.a+=soil*(windscreen?.023:.11);
  if(outside>.1&&windscreen&&railSeoul){
    // The cab looks along the line. The transverse platform strip lights
    // projected onto the side windows do not continue across this pane.
    float sky=smoothstep(-.1,.31,r.y+.05*(vCar.y-2.35));
    outgoingLight=reflection*(1.+.73*daylight)+soil*vec3(.047,.047,.044)+cold*(.007+.073*sky+.14*graze);
  }else if(outside>.1&&railSeoul&&abs(n.x)>.66&&abs(vCar.x)>railSize.x-.13){
    // Daylight catches the side glass at grazing angles. The saloon lamps
    // show through after dark, without painting platform lamps on open track.
    float sky=smoothstep(-.21,.27,r.y);
    vec3 tint=mix(vec3(.045,.051,.043),vec3(.12,.18,.21),sky);
    outgoingLight=reflection+vec3(.006,.013,.016)+daylight*tint*(.23+1.34*graze+.17*soil);
    diffuseColor.a=clamp(.56+.24*daylight+.23*graze,.56,.96);
  }else if(outside>.1){
    float sideHit=3.18/max(.09,abs(r.x));
    float wy=vCar.y+r.y*sideHit;
    float wz=vCar.z+r.z*sideHit-railBays.w;
    float columns=1.0-smoothstep(.046,.079,abs(fract(wz/5.71)-.5));
    float litSign=1.0-smoothstep(.12,.4,abs(wy-2.9));
    float lamp=1.0-smoothstep(.13,.28,abs(wy-4.31));
    float bars=.25+.75*smoothstep(.11,.28,fract(wz/4.2));
    float edgeSky=smoothstep(1.53,4.93,wy);
    float ambient=clamp(.39+length(totalSpecular)*2.83,.39,1.0);
    outgoingLight+=ambient*cold*(.042*columns+.043*litSign*bars+.23*lamp*bars+.018*edgeSky);
  } else if(!windscreen&&abs(n.x)>.66) {
    // Planar reflection of the opposite wall, seats, and real cabin strip lights.
    float toWall=(2.0*railSize.x-.138)/max(.015,abs(r.x));
    float h=vCar.y+toWall*r.y-railSize.y;
    float z=vCar.z+toWall*r.z;
    float aperture=abs(mod(z-railBays.x+.5*railBays.y,railBays.y)-.5*railBays.y);
    float seat=smoothstep(.31,.47,h)*smoothstep(-.92,-.72,-h)*smoothstep(railBays.z,railBays.z+.24,aperture);
    float glass=smoothstep(.8,.99,h)*smoothstep(-1.86,-1.56,-h);
    vec3 room=mix(vec3(.48,.43,.38),railSeat*.89,seat);
    room=mix(room,vec3(.04,.068,.077),glass);
    if(h>2.10){
      float x=vCar.x+r.x*(2.10-vCar.y+railSize.y)/max(.01,r.y);
      room+=vec3(1.15)*(1.0-smoothstep(.056,.114,abs(abs(x)-.56)));
    }
    float mullion=1.0-smoothstep(.022,.084,abs(aperture-railBays.z));
    float pillar=1.0-smoothstep(.055,.17,abs(aperture-railBays.z-.235));
    float doorPost=1.0-smoothstep(.019,.076,aperture);
    float rack=1.0-smoothstep(.019,.066,abs(h-1.714));
    float sill=1.0-smoothstep(.018,.067,abs(h-.867));
    room+=vec3(.27,.278,.284)*((mullion+pillar+doorPost)*glass+.65*(rack+sill));
    // Local trim has a second, much fainter return at the outer glass face.
    float second=1.0-smoothstep(.014,.081,abs(h-1.747));
    outgoingLight+=room*.55+vec3(.021,.028,.03)*second;
  } else if(windscreen) {
    // A very faint ghost from the dashboard glass only, below the horizon.
    float ghost=1.0-smoothstep(.08,.27,abs(vCar.y-railSize.y-.934));
    diffuseColor.a+=.03*ghost;
    outgoingLight+=ghost*vec3(.03,.085,.121);
    float zhit=(vCar.z+railSize.z+.85)/max(.33,abs(r.z));
    vec2 xy=vCar.xy+zhit*r.xy-vec2(0.,railSize.y);
    float consoleEdge=1.0-smoothstep(.008,.044,abs(xy.y-.922));
    float LCD=1.0-smoothstep(.05,.19,abs(abs(xy.x+.29)-.318));
    float boxEdge=1.0-smoothstep(.016,.048,abs(xy.x+.786));
    outgoingLight+=vec3(.014,.083,.119)*consoleEdge*LCD+vec3(.088,.08,.074)*boxEdge;
    diffuseColor.a+=.018*boxEdge;
  }
  if(windscreen&&outside>.5) {
    float ceramic=smoothstep(1.64,1.924,vHeight);
    outgoingLight*=mix(.88,.56,ceramic);
    if(railProfile==11.0){
      outgoingLight=(outgoingLight*vec3(.88,1.,.96)+vec3(.033,.055,.063))*mix(.07,1.,daylight);
      diffuseColor.a=mix(.96,.82,daylight);
    }else if(railCloth==4.0){
      bool classic=railProfile>=9.0;
      float screen=smoothstep(1.53,1.84,vHeight);
      vec3 tint=classic?vec3(.013,.021,.022):vec3(.011,.023,.037);
      if(railProfile==7.0){
        screen=smoothstep(1.49,1.65,vHeight);
        tint=mix(tint,vec3(.001,.061,.106),screen);
      }
      outgoingLight=(outgoingLight*vec3(.72,.88,.97)+tint)*mix(.068,1.,daylight);
      diffuseColor.a=mix(.97,mix(.855,.93,screen),daylight);
    }else if(railSeoul){
      // U Line, EverLine and Sillim have a graduated blue strip and a lit
      // saloon behind the glass. Preserve the station probe as the sky fades.
      bool sunStrip=railProfile==5.0;
      float screen=smoothstep(1.57,1.74,vHeight);
      vec3 tint=sunStrip?mix(vec3(.008,.022,.034),vec3(.001,.019,.06),screen):vec3(.009,.018,.025);
      outgoingLight=reflection*.72*(1.-daylight)+
        (outgoingLight*vec3(.72,.81,.88)+tint)*mix(.073,1.,daylight);
      diffuseColor.a=sunStrip?mix(.86,mix(.938,.972,screen),daylight):mix(.967,.92,daylight);
    }
    diffuseColor.a=mix(diffuseColor.a,.94,ceramic);
  }
  if(vLensUV.x>1.5){
    if(vCarEye.z>0.0)discard;
    bool marker=vLensUV.x>3.5;
    vec2 local=vLensUV-vec2(marker?4.5:2.5,.5);
    float radius=length(local);
    float blur=exp(-radius*radius*43.0)+.26*exp(-radius*radius*14.0);
    float angle=clamp(dot(n,eye),-1.0,1.0);
    outgoingLight=vec3(1.25,.004,.002);
    if(!marker){
      float mainGlow=railHeadlamps.x*blur;
      float fogGlow=railHeadlamps.y*.69*exp(-radius*radius*17.);
      blur=mainGlow+fogGlow;
      outgoingLight=mix(vec3(1.28,1.23,1.14),vec3(1.22,.79,.33),fogGlow/max(.0001,blur));
    }
    diffuseColor.a=blur*mix(.55,.054,daylight)*(.3+.7*angle*angle);
  }else if(vRail.w>12.5){
    // Printed privacy dots on the seat-end acrylic. Their pitch is in metres.
    vec2 p=vec2(abs(vCar.x),vHeight)*vec2(104.0,106.0);
    float aa=clamp(max(fwidth(p.x),fwidth(p.y)),.02,.8);
    p.x+=.5*mod(floor(p.y),2.0);
    float density=railProfile==4.0?.37:railProfile==3.0?.32:
      .46*(1.0-smoothstep(.34,.835,vHeight+.47*(abs(vCar.x)-.78)));
    float dots=1.0-smoothstep(max(.0,density-.55*aa),density+.55*aa,length(fract(p)-.5));
    dots=mix(dots,3.14*density*density,smoothstep(.25,.67,aa))*smoothstep(.0,.11,density);
    float lower=(1.0-smoothstep(.21,.407,vHeight))*.74;
    diffuseColor.a=clamp(.19+.69*dots+lower+graze*.15,.18,.95);
    outgoingLight=mix(outgoingLight,vec3(.75,.758,.72),clamp(.13+.80*dots+lower,.0,.96));
  }
`

export function makeCoatings(spec:TrainSpec,atlas:Texture,display:Texture) {
  const doors=new Vector2()
  const headlamps=new Vector2(1,0)
  const power=new Vector2(1,0)
  const plug=spec.code==='Ko'?spec.doorWidth+.039:0
  const size=new Vector4(spec.width/2,spec.floor,spec.length/2,spec.height)
  const bays=new Vector4(spec.doors[0],spec.doors[1]-spec.doors[0],spec.doorWidth/2,0)
  const plan=saloonProfile(spec)
  const seat=new Color(plan?.trim==='bucket'?0xe2e3df:plan?.seat??spec.back)
  const gloss=plan?.trim==='stainless'||plan?.trim==='regional'||plan?.trim==='rotem'?1:plan?.trim==='nine'?.16:plan?.trim==='legacy'?.65:plan?.trim==='bucket'?.42:0
  const lamps=plan?.trim==='stainless'?12:plan?.trim==='nine'?13:10
  const floor=new Vector2(plan?.trim==='gtx'?-1:gloss,(spec.length-.55)/lamps)
  const cloth=spec.code==='K1'?4:spec.code==='G'?0:'MYS'.includes(spec.code)?1:'HCTI'.includes(spec.code)?2:3
  const profile=spec.code==='K1'?
    ({312025:7,312014:8,311047:9,5111:10} as Record<string,number>)[spec.number]??0:
    ({G:1,M:2,H:3,E:4,Kj:5,Kn:5,Kk:5,K2:6,K5:11} as Record<string,number>)[spec.code]??0
  const benchLength=bays.y-spec.doorWidth-.222
  const pitch=plan?.pitch??benchLength/Math.max(1,Math.round(benchLength/.457))
  const motion=new Vector4()
  const depth=new MeshDepthMaterial()
  depth.customProgramCacheKey=()=> 'rail-depth'
  depth.onBeforeCompile=shader=>{
    shader.uniforms.railPlug={value:plug}
    shader.uniforms.railDoors={value:doors}
    shader.uniforms.railSize={value:size}
    shader.uniforms.railMotion={value:motion}
    shader.vertexShader=motionUniforms+shader.vertexShader.replace('#include <begin_vertex>',deformation)
  }
  const grain=makeGrain()
  const coatings:Coatings={
    body:new MeshStandardMaterial({vertexColors:true,side:DoubleSide}),
    glass:new MeshStandardMaterial({vertexColors:true,side:DoubleSide,transparent:true,depthWrite:false}),
    atlas:new MeshStandardMaterial({vertexColors:true,side:DoubleSide,map:atlas}),
    screen:new MeshStandardMaterial({vertexColors:true,side:DoubleSide,map:display})
  }
  for(const [key,m] of Object.entries(coatings)){
    m.name='Rolling stock / '+key
    m.forceSinglePass=true
    m.customProgramCacheKey=()=> 'rail-v3-'+key
    m.onBeforeCompile=shader=>{
      shader.uniforms.railDoors={value:doors}
      shader.uniforms.railHeadlamps={value:headlamps}
      shader.uniforms.railPower={value:power}
      shader.uniforms.railNoise={value:grain}
      shader.uniforms.railSize={value:size}
      shader.uniforms.railBays={value:bays}
      shader.uniforms.railSeat={value:seat}
      shader.uniforms.railPlug={value:plug}
      shader.uniforms.railFloor={value:floor}
      shader.uniforms.railCloth={value:cloth}
      shader.uniforms.railProfile={value:profile}
      shader.uniforms.railSeoul={value:spec.code.startsWith('K')}
      shader.uniforms.railPitch={value:pitch}
      shader.uniforms.railMotion={value:motion}
      shader.uniforms.railDarkText={value:spec.code==='G'}
      shader.vertexShader=motionUniforms+varyings+shader.vertexShader.replace('#include <begin_vertex>',deformation+`
        vRail=railFinish/vec4(255.0,255.0,32.0,1.0);
        vCar=position;
        vCarNormal=normal;
        vCarEye=(cameraPosition-(modelMatrix*vec4(transformed,1.0)).xyz)*mat3(modelMatrix);
      `)
      if(key==='glass'){
        shader.vertexShader='varying vec2 vLensUV;\n'+shader.vertexShader.replace('#include <uv_vertex>','#include <uv_vertex>\nvLensUV=uv;')
        shader.fragmentShader='varying vec2 vLensUV;\n'+shader.fragmentShader
      }
      if(key==='body')shader.fragmentShader=shader.fragmentShader.replace('#include <normal_fragment_maps>',`
        #include <normal_fragment_maps>
        if(sidePanel)normal=normalize(normal+viewMatrix[1].xyz*sheetSlope);
      `)
      // The 2 × 4 campaign grid occupies rows 512–2559 of the print atlas.
      // Switch slots in the vertex stage so the same geometry, print file and
      // mipmaps serve every car without repainting the whole canvas on each cut.
      if(key==='atlas')shader.vertexShader=shader.vertexShader.replace('#include <uv_vertex>',`
        #include <uv_vertex>
        vec2 card=vec2(vMapUv.x*2.0,(1.0-vMapUv.y)*${(atlasHeight/512).toFixed(1)}-1.0);
        if(card.y>0.0 && card.y<4.0){
          vec2 tile=floor(card);
          float slot=mod(tile.x+2.0*tile.y+railMotion.w,8.0);
          vec2 targetCard=vec2(mod(slot,2.0),floor(slot*.5));
          vMapUv+=(targetCard-tile)*vec2(.5,-1.0/${(atlasHeight/512).toFixed(1)});
        }
      `)
      shader.fragmentShader=`
        uniform vec4 railSize;
        uniform vec4 railBays;
        uniform vec4 railMotion;
        uniform vec2 railDoors;
        uniform vec2 railHeadlamps;
        uniform vec2 railPower;
        uniform vec3 railSeat;
        uniform vec2 railFloor;
        uniform float railCloth;
        uniform float railProfile;
        uniform bool railSeoul;
        uniform float railPitch;
        uniform bool railDarkText;
        uniform sampler2D railNoise;
      `+varyings+shader.fragmentShader
        .replace('#include <roughnessmap_fragment>',key==='body'?textureLayer:`
          float roughnessFactor=vRail.x;
          float metalnessFactor=vRail.y;
          float lumen=vRail.z;
          float vHeight=vCar.y-railSize.y;
          float deckGlow=0.0;
        `)
        .replace('#include <metalnessmap_fragment>','')
        .replace('#include <opaque_fragment>',(key==='body'?shading+blackout:key==='glass'?glazing:labels)+'\n#include <opaque_fragment>')
    }
  }
  return {coatings,doors,headlamps,power,bays,motion,depth,dispose:()=>{
    depth.dispose()
    grain.dispose()
    atlas.dispose()
    display.dispose()
    for(const m of Object.values(coatings))m.dispose()
  }}
}
