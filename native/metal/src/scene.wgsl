struct Camera {
    clip:mat4x4<f32>,
    shadow:mat4x4<f32>,
    eye:vec4<f32>,
    right:vec4<f32>,
    up:vec4<f32>,
    forward:vec4<f32>,
    lamp:vec4<f32>,
    direction:vec4<f32>,
    mode:vec4<f32>,
    sun:vec4<f32>
}
@group(0) @binding(0) var<uniform> camera:Camera;
@group(0) @binding(1) var panel:texture_2d<f32>;
@group(0) @binding(2) var filtered:sampler;

@group(0) @binding(3) var trees:texture_2d<f32>;
@group(1) @binding(0) var shadowMap:texture_depth_2d;
@group(1) @binding(1) var shadowSampler:sampler_comparison;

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
@fragment fn mask_shadow(o:ShadowOut) {
    if((o.flags&128u)!=0u && textureSampleLevel(trees,filtered,o.uv,1.).a<0.48){discard;}
}

fn visibility(world:vec3f,normal:vec3f)->f32{
    let p=(camera.shadow*vec4f(world+normal*0.021,1.)).xyz;
    let edge=max(abs(p.x),abs(p.y));
    if(edge>=1.){return 1.;}
    let uv=p.xy*vec2f(0.5,-0.5)+0.5;
    let visible=textureSampleCompareLevel(shadowMap,shadowSampler,uv,p.z-0.000015);
    return mix(visible,1.,smoothstep(0.76,1.,edge));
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
@fragment fn sky(v:Full)->@location(0) vec4f{
    let ray=normalize(camera.forward.xyz+v.xy.x*camera.right.xyz+v.xy.y*camera.up.xyz);
    let sun=camera.sun.xyz;
    let night=camera.mode.x;
    let y=max(0.,ray.y);
    let deep=mix(vec3f(0.093,0.284,0.575),vec3f(0.001,0.003,0.011),night);
    var color=mix(horizon(),deep,1.-exp(-3.6*y));
    let s=max(0.,dot(ray,sun));
    let p=ray.xz*2.7/(0.12+y);
    let cloud=noise(p)*0.57+noise(p*2.35)*0.27+noise(p*6.)*0.16;
    color=mix(color,vec3f(0.96,0.96,1.),smoothstep(0.45,0.73,cloud)*smoothstep(0.,0.3,y)*(1.-night)*0.77);
    color+=vec3f(1.,0.88,0.69)*(pow(s,24.)*0.35+pow(s,730.)*1.7)*(1.-night);
    if(ray.y<0.){color=mix(color,mix(vec3f(0.11,0.19,0.103),vec3f(0.008,0.013,0.015),night),smoothstep(0.,0.11,-ray.y));}
    return vec4f(color,1.);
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
}
@vertex fn vertex(@builtin(vertex_index) i:u32,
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
    return out;
}
@fragment fn shade(o:Out)->@location(0) vec4f{
    let view=camera.eye.xyz-o.world;
    let d=length(view);
    let v=view/max(0.001,d);
    let is_tree=(o.flags&128u)!=0u;
    // A canopy shares diffuse light across intersecting planes.
    let n=select(select(-o.normal,o.normal,dot(o.normal,v)>=0.),vec3f(0.,1.,0.),is_tree);
    let sun=camera.sun.xyz;
    let night=camera.mode.x;
    let tunnel=camera.mode.y;
    let day=(1.-night)*(1.-tunnel);
    var exposed=1.;
    if(day>0.){exposed=visibility(o.world,n);}
    let sunlit=max(dot(sun,n),0.)*exposed;
    let ambient=vec3f(0.38,0.45,0.54)*(0.75+n.y*0.25)*(0.84+0.16*exposed);
    let main=ambient+mix(vec3f(0.93,0.81,0.68),vec3f(1.,0.47,0.20),camera.sun.w)*sunlit;
    let dark=mix(vec3f(0.083,0.101,0.17),vec3f(0.21,0.2,0.19),tunnel);
    var irradiance=mix(dark,main,day);
    let ray=o.world-camera.lamp.xyz;
    let distanceAlong=dot(ray,camera.direction.xyz);
    if(distanceAlong>0.){
        let radial=length(ray-camera.direction.xyz*distanceAlong);
        let low=smoothstep(0.1,1.,1.-radial/(3.+distanceAlong*0.18));
        let flood=smoothstep(0.,1.,1.-radial/(4.+distanceAlong*0.5));
        let energy=low*camera.mode.z/(1.+0.00095*dot(ray,ray))+0.8*flood*camera.mode.w/(1.+0.004*dot(ray,ray));
        irradiance+=vec3f(1.,0.92,0.78)*energy*mix(2.9,0.48,day);
    }
    var lit=o.tint*irradiance;
    if((o.flags&4u)!=0u){
        let grit=hash(floor(o.world.xz*25.+o.world.y*7.));
        lit*=mix(0.65+0.6*grit,0.95,smoothstep(15.,76.,d));
    }
    // Use world coordinates so streaming a new mesh does not shift the
    // soil pattern. Attenuate fine variation before it starts to shimmer.
    if((o.flags&16u)!=0u && d<680.){
        let q=o.world.xz;
        let patches=noise(q*0.069)*0.65+noise(q*0.47)*0.35;
        let grit=noise(q*5.7)+hash(floor(q*21.))-1.;
        let earth=mix(vec3f(0.58,0.51,0.39),vec3f(0.61,0.97,0.40),smoothstep(0.26,0.74,patches));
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
        lit*=leaf.rgb*1.28;
    }
    if(!is_tree && (o.flags&1u)!=0u){lit=o.tint*1.14;}
    if(!is_tree && (o.flags&2u)!=0u){
        let reflection=reflect(-v,n);
        let fresnel=0.09+0.78*pow(1.-max(dot(n,v),0.),4.);
        lit+=vec3f(0.6,0.8,1.)*fresnel*(0.06+0.45*day)*smoothstep(-0.2,0.7,reflection.y);
        lit+=vec3f(1.,0.92,0.8)*pow(max(0.,dot(reflection,sun)),64.)*day*exposed;
    }
    if((o.flags&8u)!=0u){
        let q=o.world.xz;
        let ripples=noise(q*vec2f(0.34,1.8))+0.53*noise(q*vec2f(1.3,4.2));
        let surface=normalize(vec3f(0.018*(ripples-0.78),1.,0.063*(ripples-0.78)));
        let rayOut=reflect(-v,surface);
        let glint=pow(max(0.,dot(rayOut,sun)),180.);
        let reflection=mix(horizon(),vec3f(0.075,0.21,0.39)*day,clamp(rayOut.y*1.17,0.,1.));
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
    return vec4f(mix(lit,fog,fade),1.);
}
