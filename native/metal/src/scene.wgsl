struct Camera {
    clip:mat4x4<f32>,
    shadow:mat4x4<f32>,
    distant:mat4x4<f32>,
    headlight:mat4x4<f32>,
    eye:vec4<f32>,
    right:vec4<f32>,
    up:vec4<f32>,
    forward:vec4<f32>,
    lamp:vec4<f32>,
    direction:vec4<f32>,
    mode:vec4<f32>,
    sun:vec4<f32>,
    station:vec4f,
    platform:vec4f,
}
@group(0) @binding(0) var<uniform> camera:Camera;
@group(0) @binding(1) var panel:texture_2d<f32>;
@group(0) @binding(2) var filtered:sampler;

@group(0) @binding(3) var trees:texture_2d<f32>;
@group(0) @binding(4) var surfaces:texture_2d_array<f32>;
@group(0) @binding(5) var repeatSampler:sampler;
@group(0) @binding(6) var environment:texture_2d_array<f32>;
@group(1) @binding(0) var shadowMap:texture_depth_2d;
@group(1) @binding(1) var shadowSampler:sampler_comparison;
@group(1) @binding(2) var lampDepth:texture_depth_2d;
@group(1) @binding(3) var cityDepth:texture_depth_2d;

// Quad corner order follows Mesh::quad. The four crowns have asymmetric
// transparent margins so a regular 2x2 split cuts off branches and trunks.
fn canopy_uv(i:u32,flags:u32)->vec2f{
    let rect=array<vec4f,4>(
        vec4f(0.049,0.002,0.495,0.511),
        vec4f(0.577,0.149,0.954,0.511),
        vec4f(0.002,0.535,0.541,0.988),
        vec4f(0.565,0.529,0.996,0.996)
    )[flags&3u];
    let t=array<vec2f,4>(vec2f(0,1),vec2f(0,0),vec2f(1,0),vec2f(1,1))[i&3u];
    return mix(rect.xy,rect.zw,t);
}
struct ShadowOut{
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) flags:u32,
}
@vertex fn caster(@location(0) position:vec3f,@location(2) rgba:u32,@builtin(vertex_index) i:u32,
    @location(3) right:vec4f,@location(4) up:vec4f,@location(5) back:vec4f,@location(6) center:vec4f
)->ShadowOut{
    var out:ShadowOut;
    out.clip=camera.shadow*(mat4x4<f32>(right,up,back,center)*vec4f(position,1.));
    out.flags=rgba>>24u;
    out.uv=canopy_uv(i,out.flags);
    return out;
}
@vertex fn city_caster(@location(0) position:vec3f,@location(2) rgba:u32,@builtin(vertex_index) i:u32,
    @location(3) right:vec4f,@location(4) up:vec4f,@location(5) back:vec4f,@location(6) center:vec4f
)->ShadowOut{
    var out:ShadowOut;
    out.clip=camera.distant*(mat4x4<f32>(right,up,back,center)*vec4f(position,1.));
    out.flags=rgba>>24u;
    out.uv=canopy_uv(i,out.flags);
    return out;
}
@vertex fn lamp_caster(@location(0) position:vec3f,@location(2) rgba:u32,@builtin(vertex_index) i:u32,
    @location(3) right:vec4f,@location(4) up:vec4f,@location(5) back:vec4f,@location(6) center:vec4f
)->ShadowOut{
    var out:ShadowOut;
    out.clip=camera.headlight*(mat4x4<f32>(right,up,back,center)*vec4f(position,1.));
    out.flags=rgba>>24u;
    out.uv=canopy_uv(i,out.flags);
    return out;
}
@fragment fn mask_shadow(o:ShadowOut) {
    if((o.flags&128u)!=0u && textureSampleLevel(trees,filtered,o.uv,1.).a<0.48){discard;}
}

fn visibility(world:vec3f,normal:vec3f)->f32{
    let p=(camera.shadow*vec4f(world+normal*0.021,1.)).xyz;
    let edge=max(abs(p.x),abs(p.y));
    var nearLight=1.;
    if(edge<1.){
        let uv=p.xy*vec2f(0.5,-0.5)+0.5;
        nearLight=textureSampleCompareLevel(shadowMap,shadowSampler,uv,p.z-0.000015);
        if(edge<.76){return nearLight;}
    }
    let city=(camera.distant*vec4f(world+normal*.076,1.)).xyz;
    let outer=max(abs(city.x),abs(city.y));
    if(outer>=1.){return 1.;}
    let uv=city.xy*vec2f(.5,-.5)+.5;
    let farLight=textureSampleCompareLevel(cityDepth,shadowSampler,uv,city.z-.000025);
    return mix(nearLight,mix(farLight,1.,smoothstep(.82,1.,outer)),smoothstep(.76,1.,edge));
}
struct Full {
    @builtin(position) clip:vec4<f32>,
    @location(0) xy:vec2<f32>,
}
@vertex fn fullscreen(@builtin(vertex_index) i:u32)->Full{
    let x=f32((i<<1u)&2u);
    let y=f32(i&2u);
    var out:Full;
    out.xy=vec2f(x,y)*2.-1.;
    out.clip=vec4f(out.xy,1.,1.);
    return out;
}

const haze=vec3f(0.70,0.80,0.89);
fn horizon()->vec3f{
    let warm=mix(haze,vec3f(1.,0.53,0.32),camera.sun.w);
    return mix(warm,vec3f(0.019,0.032,0.067),camera.mode.x);
}
fn hash(p:vec2f)->f32{
    let v=fract(vec3f(p.x,p.y,p.x)*0.1031);
    let k=v+dot(v,v.yzx+33.33);
    return fract((k.x+k.y)*k.z);
}
fn noise(p:vec2f)->f32{
    let i=floor(p);
    let f=fract(p);
    let t=f*f*(3.-2.*f);
    return mix(mix(hash(i),hash(i+vec2f(1.,0.)),t.x),
        mix(hash(i+vec2f(0.,1.)),hash(i+1.),t.x),t.y);
}
fn panorama(ray:vec3f,level:f32,indoor:f32)->vec3f{
    let sun=camera.sun.xyz;
    // Both clear-sky maps have their brightest patch around U=.60.
    let azimuth=atan2(ray.x,ray.z)-atan2(sun.x,sun.z);
    let uv=vec2f(.60+azimuth*.15915494,clamp(.5-asin(clamp(ray.y,-1.,1.))*.31830989,.003,.997));
    let clear=textureSampleLevel(environment,repeatSampler,uv,0,level).rgb*1.67;
    let evening=textureSampleLevel(environment,repeatSampler,uv,1,level).rgb*.42;
    let sky=mix(clear,evening,camera.sun.w)*mix(vec3f(1.),vec3f(.021,.036,.073),camera.mode.x);
    if(indoor<=0.){return sky;}
    let local=vec2f(.5+atan2(ray.x,ray.z)*.15915494,uv.y);
    let hall=textureSampleLevel(environment,repeatSampler,local,2,max(2.,level)).rgb;
    return mix(sky,hall,indoor);
}
@fragment fn sky(v:Full)->@location(0) vec4f{
    let ray=normalize(camera.forward.xyz+v.xy.x*camera.right.xyz+v.xy.y*camera.up.xyz);
    let sun=camera.sun.xyz;
    let night=camera.mode.x;
    let y=max(0.,ray.y);
    var color=mix(horizon(),panorama(ray,0.,0.),smoothstep(0.,.13,y));
    let s=max(0.,dot(ray,sun));
    color+=vec3f(1.,0.88,0.69)*(pow(s,24.)*0.35+pow(s,730.)*1.7)*(1.-night);
    if(ray.y<0.){color=mix(color,mix(vec3f(0.11,0.19,0.103),vec3f(0.008,0.013,0.015),night),smoothstep(0.,0.11,-ray.y));}
    return vec4f(color*camera.right.w,1.);
}
@fragment fn overlay(v:Full)->@location(0) vec4f{
    let factor=camera.eye.w*(9./16.);
    let xy=v.xy*max(vec2f(1.),vec2f(factor,1./factor));
    let color=textureSample(panel,filtered,xy*vec2f(0.5,-0.5)+0.5);
    return select(color,vec4f(0.),any(abs(xy)>vec2f(1.)));
}

struct Out {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) tint:vec3f,
    @location(3) @interpolate(flat) flags:u32,
    @location(4) uv:vec2f,
    @location(5) @interpolate(flat) roomSeed:vec2f,
}
@vertex fn vertex(@builtin(vertex_index) i:u32,@builtin(instance_index) instance:u32,
    @location(0) position:vec3f, @location(1) normal:vec3f, @location(2) rgba:u32,
    @location(3) right:vec4f, @location(4) up:vec4f, @location(5) back:vec4f,
    @location(6) center:vec4f
)->Out{
    // Do the large subtraction first. Outlying routes are tens of km from the
    // origin, but the cab dials and their markings are only millimetres apart.
    let basis=mat3x3<f32>(right.xyz,up.xyz,back.xyz);
    let local=basis*position;
    let relative=(center.xyz-camera.eye.xyz)+local;
    var out:Out;
    out.world=center.xyz+local;
    out.clip=camera.clip*vec4f(relative,1.);
    out.normal=normalize(basis*vec3f(normal.xy,normal.z/dot(back.xyz,back.xyz)));
    let rgb=vec3f(f32(rgba>>16u&255u),f32(rgba>>8u&255u),f32(rgba&255u))/255.;
    out.tint=pow(rgb,vec3f(2.2));
    out.flags=rgba>>24u;
    out.uv=canopy_uv(i,out.flags);
    out.roomSeed=position.xz+position.y*vec2f(.37,-.67);
    if(out.flags==6u || out.flags==7u){
        out.uv=array<vec2f,4>(vec2f(0,0),vec2f(1,0),vec2f(1,1),vec2f(0,1))[i&3u];
    }
    if(instance==1u && out.flags==67u){
        out.uv=position.xy;
        out.flags=68u;
    }
    return out;
}
@fragment fn glass(o:Out)->@location(0) vec4f{
    let v=normalize(camera.eye.xyz-o.world);
    let n=normalize(o.normal);
    let r=reflect(-v,n);
    let grazing=pow(1.-saturate(abs(dot(v,n))),5.);
    if(o.flags==68u){
        let dust=noise(o.uv*25.)*noise(o.uv*91.);
        let panel=panorama(r,4.,1.)*.57;
        return vec4f(panel+vec3f(.022,.032,.036),.033+.15*grazing+.018*dust);
    }
    let day=(1.-camera.mode.x)*(1.-camera.mode.y);
    let inside=1.-smoothstep(8.,13.,abs(dot(camera.eye.xz-camera.station.xz,camera.platform.xy)));
    let light=panorama(r,1.,max(camera.mode.y,inside))*camera.right.w;
    let gleam=pow(saturate(dot(r,camera.sun.xyz)),180.)*day;
    let dust=noise(o.world.xz*1.6+o.world.y*.7);
    return vec4f(light*o.tint+vec3f(gleam),.105+.59*grazing+.052*dust);
}
@fragment fn shade(o:Out)->@location(0) vec4f{
    let view=camera.eye.xyz-o.world;
    let d=length(view);
    let v=view/max(0.001,d);
    let is_tree=(o.flags&128u)!=0u;
    // A canopy shares diffuse light across intersecting planes.
    let face=select(select(-o.normal,o.normal,dot(o.normal,v)>=0.),vec3f(0.,1.,0.),is_tree);
    var n=face;
    var albedo=o.tint;
    var rough=0.7;
    let mapped=(o.flags&64u)!=0u;
    // World-space derivatives keep the mip level continuous across the
    // five-metre mesh segments, even when the streaming window changes.
    let dx=dpdx(o.world);
    let dy=dpdy(o.world);
    if(mapped){
        // 67 is routed to the separate glazing pipeline.
        let layer=i32(o.flags)-select(64,65,o.flags>67u);
        let horizontal=abs(n.y)>0.7;
        let axis=select(select(vec3f(1,0,0),vec3f(0,0,1),abs(n.x)>abs(n.z)),vec3f(1,0,0),horizontal);
        let vertical=select(vec3f(0,-1,0),vec3f(0,0,1),horizontal);
        let scale=array<f32,5>(2.12,1.27,3.6,1.48,2.5)[layer];
        let uv=vec2f(dot(o.world,axis),dot(o.world,vertical))/scale;
        let du=vec2f(dot(dx,axis),dot(dx,vertical))/scale;
        let dv=vec2f(dot(dy,axis),dot(dy,vertical))/scale;
        let colour=textureSampleGrad(surfaces,repeatSampler,uv,layer*2,du,dv);
        let tangent=textureSampleGrad(surfaces,repeatSampler,uv,layer*2+1,du,dv).rg*2.-1.;
        let strength=array<f32,5>(.36,.75,.75,1.25,.68)[layer];
        let bump=axis*tangent.x-vertical*tangent.y;
        n=normalize(face+strength*(bump-face*dot(face,bump)));
        rough=clamp(colour.a*select(1.,0.65,layer==0),0.18,0.96);
        albedo=min(vec3f(.86),albedo*pow(colour.rgb,vec3f(2.2))*1.45);
    }
    let sun=camera.sun.xyz;
    let night=camera.mode.x;
    let tunnel=camera.mode.y;
    let day=(1.-night)*(1.-tunnel);
    var exposed=1.;
    if(day>0.){exposed=visibility(o.world,n);}
    let sunlit=max(dot(sun,n),0.)*exposed;
    let hemi=mix(vec3f(.23,.186,.15),vec3f(.38,.45,.54),n.y*.5+.5);
    var ambient=hemi*(.77+.23*exposed);
    if(day>.01 && d<160.){
        let reflectedSky=panorama(normalize(vec3f(n.x,max(.08,n.y),n.z)),6.,0.);
        ambient=mix(ambient,clamp(reflectedSky,.12*hemi,1.45*hemi),.19*(1.-smoothstep(80.,160.,d)));
    }
    let main=ambient+mix(vec3f(0.93,0.81,0.68),vec3f(1.,0.47,0.20),camera.sun.w)*sunlit;
    let dark=mix(vec3f(0.083,0.101,0.17),vec3f(0.21,0.2,0.19),tunnel);
    var irradiance=mix(dark,main,day);
    // Approximate the long fluorescent rows as area lights. Transverse
    // falloff and a separate west window term avoid lighting the whole
    // station like an outdoor platform. All distances are in metres.
    let delta=o.world-camera.station.xyz;
    let across=dot(delta.xz,camera.platform.xy);
    let along=dot(delta.xz,vec2f(camera.platform.y,-camera.platform.x));
    let halfWidth=camera.platform.z+4.25;
    let room=(1.-smoothstep(camera.station.w-2.,camera.station.w+1.,abs(along)))*
        (1.-smoothstep(halfWidth,halfWidth+.2,abs(across)))*
        smoothstep(-.7,0.,delta.y)*(1.-smoothstep(6.55,6.85,delta.y));
    let campus=camera.platform.w!=0.;
    let enclosed=room*select(tunnel,1.,campus);
    let lightDist=abs(across)-camera.platform.z;
    if(enclosed>0.){
        let window=select(0.,day*smoothstep(-2.,halfWidth,across*camera.platform.w),campus);
        let falloff=1./(1.+lightDist*lightDist*.23);
        let fixture=vec3f(0.62,0.68,0.66)*falloff*(.68+.32*n.y);
        let bounce=vec3f(.12,.125,.12)+vec3f(.29,.34,.39)*window;
        let contact=mix(.5,1.,smoothstep(0.,.55,halfWidth-abs(across)));
        let interior=(fixture+bounce)*mix(1.,contact,saturate(n.y))+vec3f(.68,.61,.5)*sunlit*window;
        irradiance=mix(irradiance,interior,enclosed);
    }
    let ray=o.world-camera.lamp.xyz;
    let distanceAlong=dot(ray,camera.direction.xyz);
    if(distanceAlong>0. && distanceAlong<180. && (camera.mode.z+camera.mode.w)>0.){
        let radial=length(ray-camera.direction.xyz*distanceAlong);
        let low=smoothstep(0.1,1.,1.-radial/(3.+distanceAlong*0.18));
        let flood=smoothstep(0.,1.,1.-radial/(4.+distanceAlong*0.5));
        let energy=low*camera.mode.z/(1.+0.00095*dot(ray,ray))+0.8*flood*camera.mode.w/(1.+0.004*dot(ray,ray));
        if(energy>.0001){
            let projected=camera.headlight*vec4f(o.world+n*.024,1.);
            let uv=projected.xy/projected.w*vec2f(.5,-.5)+.5;
            let visible=textureSampleCompareLevel(lampDepth,shadowSampler,uv,projected.z/projected.w-.00004);
            let incidence=saturate(dot(n,-normalize(ray)));
            irradiance+=vec3f(1.,0.92,0.78)*energy*mix(2.9,0.48,day)*visible*
                (.24+.76*sqrt(incidence))*(1.-smoothstep(130.,180.,distanceAlong));
        }
    }
    var lit=albedo*irradiance;
    if(mapped){
        let r=reflect(-v,n);
        let fresnel=0.04+0.72*pow(1.-saturate(dot(v,n)),5.);
        let specular=pow(saturate(dot(r,sun)),mix(180.,8.,rough));
        lit+=fresnel*(1.-rough)*(ambient*day+exposed*day*specular*vec3f(3.1,2.8,2.5));
        if(enclosed>0. && o.flags==64u && r.y>.04){
            let rayLength=(select(6.56,6.24,campus)-delta.y)/r.y;
            let hit=delta.xz+r.xz*rayLength;
            let offset=abs(dot(hit,camera.platform.xy))-camera.platform.z;
            let longitudinal=dot(hit,vec2f(camera.platform.y,-camera.platform.x));
            let blur=.12+rough*rayLength*.095;
            let strip=exp(-offset*offset/(blur*blur))*.15/blur;
            let end=1.-smoothstep(camera.station.w-2.,camera.station.w,abs(longitudinal));
            lit+=vec3f(1.15,1.24,1.18)*strip*end*enclosed*(.37+fresnel);
        }
    }
    if(o.flags==4u){
        let grit=hash(floor(o.world.xz*25.+o.world.y*7.));
        lit*=mix(0.65+0.6*grit,0.95,smoothstep(15.,76.,d));
    }
    if(o.flags==12u && d<260.){
        let q=o.world.xz;
        let patches=noise(q*.31)+.28*noise(q*1.92);
        let fleck=hash(floor(q*76.))-.5;
        let close=1.-smoothstep(.014,.045,max(length(dx),length(dy)));
        let repair=smoothstep(.77,.81,patches);
        lit*=1.+(.21*(patches-.5)-.15*repair+.46*fleck*close)*(1.-smoothstep(120.,260.,d));
    }
    // Use world coordinates so streaming a new mesh does not shift the
    // soil pattern. Attenuate fine variation before it starts to shimmer.
    if((o.flags&16u)!=0u && d<680.){
        let q=o.world.xz;
        let patches=noise(q*0.069)*0.65+noise(q*0.47)*0.35;
        let grit=noise(q*5.7)+hash(floor(q*21.))-1.;
        let earth=mix(vec3f(0.58,0.51,0.39),vec3f(0.61,0.83,0.40),smoothstep(0.26,0.74,patches));
        let texture=earth*(0.74+0.55*patches+grit*0.47*(1.-smoothstep(13.,88.,d)));
        lit*=mix(texture,vec3f(1.),smoothstep(240.,680.,d));
    }
    if((o.flags&32u)!=0u && d<460.){
        let q=o.world.xz+o.world.y*vec2f(0.59,-0.83);
        let clumps=noise(q*1.7)+0.55*noise(q*4.9);
        let leaf=noise(q*13.)-0.5;
        let bright=clamp(0.16+clumps*0.78+leaf*0.84*(1.-smoothstep(27.,97.,d)),0.22,1.7);
        let scatter=o.tint*vec3f(0.91,1.22,0.49)*0.12*day;
        lit=mix((lit+scatter)*bright,lit,smoothstep(150.,460.,d));
    }
    if(is_tree){
        let lod=clamp(log2(max(1.,d*0.084)),0.,4.);
        let leaf=textureSampleLevel(trees,filtered,o.uv,lod);
        if(leaf.a<0.39){discard;}
        let base=select(.51,.99,(o.flags&2u)!=0u);
        let crown=clamp((base-o.uv.y)*2.,0.,1.);
        let scatter=pow(saturate(dot(-v,sun)),4.)*day;
        lit=leaf.rgb*(lit*(.79+.56*crown)+vec3f(.19,.24,.09)*scatter);
    }
    if(o.flags==1u || o.flags==3u){lit=o.tint*1.14;}
    if(!is_tree && !mapped && (o.flags&2u)!=0u){
        let reflection=reflect(-v,n);
        let fresnel=0.09+0.78*pow(1.-max(dot(n,v),0.),4.);
        lit+=panorama(reflection,2.5,max(tunnel,enclosed))*fresnel*.65;
        lit+=vec3f(1.,0.92,0.8)*pow(max(0.,dot(reflection,sun)),64.)*day*exposed;
    }
    if(o.flags==6u || o.flags==7u){
        // The first vertex of each window is shared by both triangles.
        // Partition distant ribbons into rooms, keeping each pane intact.
        let count=select(1.,6.,o.flags==7u);
        let id=o.roomSeed+floor(o.uv.x*count);
        let warm=hash(id+vec2f(41.,73.));
        let curtain=fract(o.uv.x*count);
        let blind=mix(.29,1.,smoothstep(.02,.10,curtain)*(1.-smoothstep(.92,.98,curtain)));
        let glow=mix(vec3f(1.,.56,.24),vec3f(.68,.83,1.),warm);
        lit+=glow*blind*night*smoothstep(.57,.86,hash(id))*(.34+.4*warm);
    }
    if(o.flags==8u){
        let q=o.world.xz;
        let ripples=noise(q*vec2f(0.34,1.8))+0.53*noise(q*vec2f(1.3,4.2));
        let surface=normalize(vec3f(0.018*(ripples-0.78),1.,0.063*(ripples-0.78)));
        let rayOut=reflect(-v,surface);
        let glint=pow(max(0.,dot(rayOut,sun)),180.);
        let reflection=mix(horizon(),panorama(rayOut,2.,0.),smoothstep(0.,.28,rayOut.y));
        let fresnel=0.07+0.36*pow(1.-abs(v.y),6.);
        lit=mix(lit*(0.72+0.31*ripples),reflection,fresnel);
        lit+=vec3f(1.6,1.4,1.3)*glint*day*exposed;
    }
    // Keep distant relief visible in clear daylight. Close haze gives
    // depth to city blocks while the second term fades the 12 km apron.
    let air=mix(0.000152,0.00026,night);
    let depth=d*mix(air,0.0039,tunnel)+0.32*(1.-exp(-d/870.));
    let fade=1.-exp(-pow(depth,1.45));
    let fog=mix(horizon(),vec3f(0.013,0.016,0.021),tunnel);
    return vec4f(mix(lit,fog,fade)*camera.right.w,1.);
}
