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
    screen_plane:vec4f,
    coach:vec4f,
    coach_inverse:mat4x4f,
    cabin_riders:vec4f,
    water:vec4f, // mirror enabled, reserved, clock, Han level
    water_clip:mat4x4f,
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
@group(1) @binding(4) var floorView:texture_2d<f32>;
@group(1) @binding(5) var doorView:texture_2d<f32>;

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
// passengers.ts standing leg morphs. Only walkers supply nonzero weights;
// use the same local pose for sunlight, headlights and reflections.
fn gait(p:vec3f, stride:f32, lift:f32)->vec3f{
    if(stride==0. && lift==0.){return p;}
    let leg=max(0.,1.-p.y/.893);
    let side=sign(p.x);
    return p+leg*vec3f(0.,.07*max(0.,-side*lift),side*.25*stride);
}
@vertex fn caster(@location(0) position:vec3f,@location(2) rgba:u32,@builtin(vertex_index) i:u32,
    @location(3) right:vec4f,@location(4) up:vec4f,@location(5) back:vec4f,@location(6) center:vec4f
)->ShadowOut{
    var out:ShadowOut;
    let p=mat3x3f(right.xyz,up.xyz,back.xyz)*gait(position,right.w,up.w)+center.xyz;
    out.clip=camera.shadow*vec4f(p,1.);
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
    let p=mat3x3f(right.xyz,up.xyz,back.xyz)*gait(position,right.w,up.w)+center.xyz;
    out.clip=camera.headlight*vec4f(p,1.);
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
    // Sodium and LED skyglow over Seoul: warmer, not brighter, than the
    // old blue haze (luminance .032 -> .034), so night fog keeps its depth.
    return mix(warm,vec3f(.036,.033,.045),camera.mode.x);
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
// The centres of the opal lenses are 0.61 m past the panel datum
// in each 4.8 m bay (see scenery/hanyang/ceiling.rs).
fn troughDistance(south:f32)->f32{
    return abs(fract((south-.61)/4.8+.5)-.5)*4.8;
}
// Hours since noon: dusk is about 6, midnight 12 and dawn 18.
fn night_hours()->f32{return fract(camera.water.z/86400.+.5)*24.;}
// Horizontal outward normal and the along-facade axis of a wall.
fn facade_axes(n:vec3f)->vec4f{
    let h=n.xz;
    let l=length(h);
    let o=select(vec2f(1.,0.),h/max(l,1e-4),l>.3);
    return vec4f(o,-o.y,o.x);
}
// Plane offset, along-wall position and height of a window's first
// vertex. Every storey of a ribbon shares the first two exactly.
fn facade_frame(world:vec3f,n:vec3f)->vec4f{
    let a=facade_axes(n);
    return vec4f(dot(world.xz,a.xy),dot(world.xz,a.zw),world.y,0.);
}
// Window glazing: 6 and 7 house dwellings, 10 and 11 offices (scenery.rs
// OFFICE_WINDOW, set from the building's style). The low bit marks a
// storey-long ribbon, as LIT does for 7.
fn glazing(flags:u32)->bool{return flags==6u || flags==7u || flags==10u || flags==11u;}
// 0: 2700 K incandescent, .5: 4000 K, 1: 6500 K LED panel (linear RGB).
fn lamp_colour(t:f32)->vec3f{
    let warm=mix(vec3f(1.,.55,.24),vec3f(1.,.80,.60),saturate(t*2.));
    return mix(warm,vec3f(.80,.89,1.),saturate(t*2.-1.));
}
// Expected shares behind the per-room thresholds in window_light.
fn home_share(s:f32)->f32{
    let arrived=saturate((s-5.)/2.2);
    let awake=1.-pow(saturate((s-9.6)/6.),.556);
    return max(arrived*awake,.3*saturate((s-16.4)/2.));
}
fn office_share(s:f32)->f32{
    let open=1.-pow(saturate((s-7.)/4.5),.667);
    return .07+.93*max(open,saturate((s-18.3)/1.5));
}
// Interior light seen through one window at the current clock, before
// night and Fresnel weighting. Building, storey, dwelling and room are
// keyed to fixed facade coordinates; footprint is metres per pixel
// along the wall, used to fade rooms to their storey's expectation
// before they shimmer.
fn window_light(f:vec4f,normal:vec3f,world:vec3f,uv:vec2f,ribbon:bool,office:bool,footprint:f32)->vec3f{
    let s=night_hours();
    let axes=facade_axes(normal);
    // Building traits follow the facade plane alone, so the split balcony
    // banks of one slab and its near panes agree. Each ribbon's exact
    // start (shared by all its storeys) seeds only its dwellings. Offices
    // come from the building's style, never this hash, so both faces of a
    // corner keep one use.
    let plane=round(f.x*.5);
    let block=vec2f(plane,plane*.618+7.);
    let b=vec4f(hash(block),hash(block+vec2f(31.,17.)),hash(block+vec2f(11.,5.)),hash(block+vec2f(2.,13.)));
    let line=vec2f(plane,select(floor(f.y/45.),round(f.y*2.),ribbon));
    let seed=vec2f(hash(line+vec2f(5.,3.)),hash(line+vec2f(23.,41.)))*97.+vec2f(3.,5.);
    let width=select(mix(2.7,3.9,b.y),mix(4.6,8.,b.y),office);
    let rooms=2.+floor(fract(b.x*7.31)*2.99);
    let level=round(f.z*4.)%2048.;
    let storey=seed+vec2f(level*.37,level*1.31);
    let occupancy=mix(.5,.93,b.w)*mix(.62,1.3,hash(storey+vec2f(12.,1.)));
    var room=round(f.y*4.)%4096.;
    var x=uv.x;
    var unit=floor(f.y/(width*rooms))%1024.;
    if(ribbon){
        let along=(dot(world.xz,axes.zw)-f.y)/width;
        room=floor(along);
        x=fract(along);
        unit=floor(room/rooms);
    }
    let fine=1.-smoothstep(.04*width,.16*width,footprint);
    let coarse=1.-smoothstep(.3*width,.9*width,footprint);
    let U=storey+vec2f(unit*1.73,unit*.61);
    let R=storey+vec2f(room*.91,room*2.17);
    let h=hash(R+vec2f(1.,1.));
    var glow=0.;
    var temp=.1;
    var cover=1.;
    var fabric=vec3f(1.);
    // Each room's ceiling fitting sits off the window centre.
    let lampX=.25+.5*hash(R+vec2f(10.,10.));
    let lampOffset=(x-lampX)/.3;
    let spot=mix(1.,.7+.45*exp(-lampOffset*lampOffset),fine);
    var mean=vec3f(0.);
    if(office){
        // Whole storeys stay on until the last team leaves; a few remain
        // lit all night. Zones of desks are switched separately.
        let late=7.+4.5*pow(hash(storey+vec2f(5.,1.)),1.5);
        let morning=18.3+1.5*hash(storey+vec2f(8.,4.));
        let open=s<late || s>morning || hash(storey+vec2f(1.,9.))<.07;
        glow=select(0.,mix(.46,.64,hash(R+vec2f(3.,3.))),open && h<.84);
        temp=mix(.6,.92,b.x);
        cover=mix(1.,.86+.14*spot,fine);
        mean=lamp_colour(temp)*.55*.84*office_share(s)*mix(.62,1.3,hash(storey+vec2f(12.,1.)));
    }else{
        let home=hash(U+vec2f(1.,0.))<occupancy;
        let arrive=5.+2.2*hash(U+vec2f(2.,0.));
        let sleep=9.6+6.*pow(hash(U+vec2f(3.,0.)),1.8);
        let wake=16.4+2.*hash(U+vec2f(4.,0.));
        let morning=hash(U+vec2f(5.,0.))<.3 && s>wake;
        let evening=s>arrive && s<sleep;
        // The living room follows the household; bedrooms switch off
        // earlier, and a reading lamp or television outlasts bedtime.
        let living=select(hash(R+vec2f(6.,6.))<.4,room-unit*rooms==floor(hash(U+vec2f(6.,0.))*rooms),ribbon);
        let bedtime=arrive+(sleep-arrive)*(.3+.7*hash(R+vec2f(2.,2.)));
        var on=0.;
        if(home){
            if(living){
                on=select(0.,1.,evening || morning);
            }else if(h<.55 && ((s>arrive && s<bedtime) || (morning && h<.3))){
                on=1.;
            }else if(hash(R+vec2f(4.,4.))<.08 && s>sleep && s<sleep+1.+2.*h){
                on=.28;
            }
        }else if(hash(R+vec2f(5.,5.))<.035){
            on=.2;
        }
        // Korean flats favour cool LED panels in the living room and warm
        // bedroom lamps; each block has its own fitting generation.
        temp=select(mix(.12,.85,h),mix(.4,1.,.6*hash(R+vec2f(7.,7.))+.4*b.y),living);
        temp=select(.08,temp,on>.5);
        glow=on*mix(.48,.8,hash(R+vec2f(8.,8.)));
        let c=hash(R+vec2f(9.,9.));
        let fold=.25+.5*hash(R+vec2f(11.,11.));
        let side=select(x,1.-x,hash(R+vec2f(12.,12.))<.5);
        let edges=1.-smoothstep(0.,.12,x)+smoothstep(.88,1.,x);
        if(c<.38){
            cover=spot;
        }else if(c<.72){
            // Sheer curtains diffuse the lamp into an even, tinted glow.
            cover=.5;
            fabric=mix(vec3f(1.,.9,.76),vec3f(.96,.97,1.),hash(R+vec2f(13.,13.)));
        }else if(c<.88){
            cover=mix(.62,mix(spot,.3,smoothstep(fold-.03,fold+.03,side)),fine);
        }else{
            cover=.1+.28*edges*fine;
            fabric=vec3f(1.,.84,.66);
        }
        mean=lamp_colour(.55+.3*b.y)*home_share(s)*occupancy*.62*.66*.62;
    }
    // Sill and head frames shade the top and bottom of the opening.
    let rim=1.-.3*smoothstep(.72,1.,abs(uv.y*2.-1.))*fine;
    let exact=lamp_colour(temp)*fabric*glow*cover*rim;
    return mix(mean,exact,coarse);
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
    return textureLoad(panel,vec2i(v.clip.xy),0);
}

struct Out {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) tint:vec3f,
    @location(3) @interpolate(flat) flags:u32,
    @location(4) uv:vec2f,
    @location(5) @interpolate(flat) roomSeed:vec2f,
    @location(6) coachLocal:vec4f,
    @location(7) @interpolate(flat) facade:vec4f,
}
@vertex fn vertex(@builtin(vertex_index) i:u32,@builtin(instance_index) instance:u32,
    @location(0) position:vec3f, @location(1) normal:vec3f, @location(2) rgba:u32,
    @location(3) right:vec4f, @location(4) up:vec4f, @location(5) back:vec4f,
    @location(6) center:vec4f
)->Out{
    // Do the large subtraction first. Outlying routes are tens of km from the
    // origin, but the cab dials and their markings are only millimetres apart.
    let basis=mat3x3<f32>(right.xyz,up.xyz,back.xyz);
    let local=basis*gait(position,right.w,up.w);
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
    out.coachLocal=vec4f(position.xy/camera.coach.xy,position.z,f32(instance));
    if(f32(instance)>=camera.cabin_riders.x && f32(instance)<camera.cabin_riders.y){
        let p=camera.coach_inverse*vec4f(out.world,1.);
        // Negative instance marks fabric rather than a coach surface.
        out.coachLocal=vec4f(p.xy/camera.coach.xy,p.z,-1.);
        out.flags=80u;
    }
    if(out.flags>=80u && out.flags<=83u){
        out.uv=position.xz;
        out.roomSeed=vec2f(0.,dot(right.xyz,camera.eye.xyz-center.xyz)/camera.coach.x);
    }
    out.facade=vec4f(0.);
    if(glazing(out.flags)){
        out.uv=array<vec2f,4>(vec2f(0,0),vec2f(1,0),vec2f(1,1),vec2f(0,1))[i&3u];
        out.facade=facade_frame(out.world,out.normal);
    }
    if(instance==1u && out.flags==67u){
        out.uv=position.xy;
        out.flags=68u;
    }
    // Mesh::quad runs along the street first, then across. Only the street
    // deck and the tops of Seongsu/Hanyang walks need a local paving frame;
    // parking, paths and tiled station walls share their source materials.
    let carriageway=rgba==0x0c555658u;
    let walk=rgba==0x41bab3a6u || rgba==0x00b9aca0u;
    if((carriageway || walk) && abs(out.normal.y)>.95 && out.flags!=80u){
        out.flags=select(13u,14u,walk);
        let corner=array<vec2f,4>(vec2f(0,0),vec2f(0,1),vec2f(1,1),vec2f(1,0))[i&3u];
        // Reuse the unused coach varying. Camera-relative derivatives avoid
        // losing the centimetre-scale differences in city coordinates.
        out.coachLocal=vec4f(corner,relative.xz);
        out.roomSeed=out.world.xz;
    }
    return out;
}
struct Reflection {
    @builtin(position) clip:vec4f,
    @location(0) colour:vec3f,
    @location(1) clipDistance:f32,
}

// The Han pass draws only the static landscape, already in world space.
// A transparent clear leaves sky visible wherever no bank or bridge projects.
struct RiverReflection {
    @builtin(position) clip:vec4f,
    @location(0) colour:vec3f,
    @location(1) clipDistance:f32,
    @location(2) @interpolate(flat) glow:vec3f,
}
@vertex fn reflected_river(@location(0) p:vec3f,@location(1) normal:vec3f,@location(2) rgba:u32)->RiverReflection{
    var out:RiverReflection;
    out.clipDistance=p.y-camera.water.w;
    let mirrored=vec3f(p.x,camera.water.w-out.clipDistance,p.z);
    out.clip=camera.clip*vec4f(mirrored-camera.eye.xyz,1.);
    let flags=rgba>>24u;
    let rgb=vec3f(f32(rgba>>16u&255u),f32(rgba>>8u&255u),f32(rgba&255u))/255.;
    let night=camera.mode.x;
    let lamp=flags==1u || flags==3u;
    out.colour=rgb*rgb*select(mix(.44,.047,night),1.14,lamp);
    out.glow=vec3f(0.);
    if(glazing(flags)){
        // The blurred image needs only each storey's expected glow. Every
        // vertex keys its own frame, but the flat output keeps the first
        // vertex's, so both triangles match the frame the main view lights.
        let f=facade_frame(p,normal);
        out.glow=window_light(f,normal,p,vec2f(.5),(flags&1u)!=0u,flags>=10u,1e6)*night;
    }
    if(flags==8u || (flags&128u)!=0u){out.clip=vec4f(0.,0.,-1.,1.);}
    return out;
}
@fragment fn river_mirror(i:RiverReflection)->@location(0) vec4f{
    if(i.clipDistance<.01){discard;}
    return vec4f(i.colour+i.glow,1.);
}
@vertex fn reflected(@location(0) p:vec3f,@location(2) rgba:u32,
    @location(3) right:vec4f,@location(4) up:vec4f,@location(5) back:vec4f,@location(6) center:vec4f
)->Reflection{
    var point=mat3x3<f32>(right.xyz,up.xyz,back.xyz)*gait(p,right.w,up.w)+center.xyz;
    let plane=camera.station.y+1.135;
    var out:Reflection;
    let height=point.y-plane;
    out.clipDistance=height;
    point.y=plane-height;
    out.clip=camera.clip*vec4f(point-camera.eye.xyz,1.);
    let flags=rgba>>24u;
    let rgb=vec3f(f32(rgba>>16u&255u),f32(rgba>>8u&255u),f32(rgba&255u))/255.;
    let lamp=flags==1u && height>2.8;
    out.colour=pow(rgb,vec3f(2.2))*select(.29,4.5,lamp);
    return out;
}
@vertex fn reflected_door(@location(0) p:vec3f,@location(2) rgba:u32,
    @location(3) right:vec4f,@location(4) up:vec4f,@location(5) back:vec4f,@location(6) center:vec4f
)->Reflection{
    let point=mat3x3<f32>(right.xyz,up.xyz,back.xyz)*gait(p,right.w,up.w)+center.xyz;
    let plane=camera.screen_plane;
    var out:Reflection;
    let distance=dot(point-camera.station.xyz,plane.xyz)+plane.w;
    out.clipDistance=distance-.12;
    out.clip=camera.clip*vec4f((point-camera.eye.xyz)-2.*plane.xyz*distance,1.);
    let flags=rgba>>24u;
    let rgb=vec3f(f32(rgba>>16u&255u),f32(rgba>>8u&255u),f32(rgba&255u))/255.;
    // The coated side facing the aisle sees the lit face of the trim;
    // unlit masonry recedes behind the overhead signs in the glass.
    let yellowPaper=flags==76u && rgb.b<.4;
    let light=select(.15,1.45,flags==1u);
    if(flags==70u){
        let height=point.y-camera.station.y;
        let brightness=.12+.08*smoothstep(1.15,3.8,height);
        out.colour=pow(rgb,vec3f(2.2))*brightness;
        return out;
    }
    if(flags==71u || flags==72u || flags==73u){
        // The dark panes see the lit aisle floor and its ochre safety band.
        out.colour=pow(rgb,vec3f(2.2))*select(.25,.40,flags==72u);
        return out;
    }
    if(yellowPaper){
        out.colour=vec3f(1.65,1.48,.065);
        return out;
    }
    out.colour=pow(rgb,vec3f(2.2))*select(light,.28,flags==76u && !yellowPaper);
    return out;
}
@fragment fn mirror(i:Reflection)->@location(0) vec4f{
    if(i.clipDistance<.024 || i.clipDistance>4.8){discard;}
    return vec4f(i.colour,1.);
}
@fragment fn door_mirror(i:Reflection)->@location(0) vec4f{
    if(i.clipDistance<.024){discard;}
    return vec4f(i.colour,1.);
}
@fragment fn glass(o:Out)->@location(0) vec4f{
    let v=normalize(camera.eye.xyz-o.world);
    let n=normalize(o.normal);
    let r=reflect(-v,n);
    let grazing=pow(1.-saturate(abs(dot(v,n))),5.);
    if(o.flags==79u){
        let reflection=panorama(r,2.,camera.mode.y);
        let pane=o.coachLocal.zy;
        let streak=noise(pane*vec2f(55.,3.));
        let haze=noise(pane*7.)*streak;
        let opacity=select(.15,.70,dot(v,n)>0.)+.29*grazing;
        let reflected=mix(vec3f(.025,.034,.04),reflection,.16+.2*grazing);
        return vec4f(.045*o.tint+reflected+vec3f(.018)*haze,opacity);
    }
    if(o.flags==68u){
        let dust=noise(o.uv*25.)*noise(o.uv*91.);
        let panel=panorama(r,4.,1.)*.57;
        return vec4f(panel+vec3f(.022,.032,.036),.033+.15*grazing+.018*dust);
    }
    let day=(1.-camera.mode.x)*(1.-camera.mode.y);
    let dust=noise(o.world.xz*1.6+o.world.y*.7);
    // Tinted safety glass facing the covered platform. Retain a faint
    // sightline through to the opposite platform, strongest head-on.
    let platformEye=dot(camera.eye.xyz-camera.station.xyz,camera.screen_plane.xyz)+camera.screen_plane.w;
    if(o.flags==77u && platformEye>0. && camera.forward.w>0.){
        let uv=o.clip.xy/vec2f(camera.forward.w,camera.up.w);
        // Surface waviness displaces both images together; the rear
        // image spreads further along the pane at oblique angles.
        let sheet=vec2f(dot(o.world.xz,vec2f(camera.platform.y,-camera.platform.x)),o.world.y);
        let ripple=vec2f(noise(sheet*vec2f(1.5,2.8)),noise(sheet*vec2f(2.2,1.8)+3.))-.5;
        let centre=uv+ripple*(.001+.004*grazing);
        let image=textureSampleLevel(doorView,filtered,centre,0.).rgb;
        // Small displacement through the rear surface of laminated glass.
        let ghost=textureSampleLevel(doorView,filtered,centre+vec2f(.0025,.001)*(1.+grazing),0.).rgb;
        let incidence=abs(dot(v,n));
        let transmission=smoothstep(.49,.91,incidence);
        let tint=vec3f(.009,.006,.012)+mix(image,ghost,.36)*(.34+.97*grazing);
        return vec4f(tint*(.76+.3*dust),mix(.98+.019*grazing,.36,transmission));
    }
    // A pane reflects its surroundings, not the camera's distance to
    // the tracks. Dirt broadens the clear glass lobe (web roughness .12).
    let rough=.12+.14*dust;
    let light=panorama(r,rough*7.,camera.mode.y);
    let gleam=pow(saturate(dot(r,camera.sun.xyz)),10./(rough*rough))*day;
    // Looking out through the clerestory from shade, scattered daylight
    // veils the street behind the dusty glass, not the low safety panels.
    let local=o.world-camera.station.xyz;
    let wall=abs(dot(local.xz,camera.platform.xy))-camera.platform.z;
    let inner=abs(dot(camera.eye.xz-camera.station.xz,camera.platform.xy))-camera.platform.z;
    let opening=smoothstep(2.,3.,wall)*(1.-smoothstep(4.,5.,wall))*
        (1.-smoothstep(.8,2.5,inner))*smoothstep(2.35,2.65,local.y)*
        (1.-smoothstep(5.5,6.,local.y))*(1.-smoothstep(camera.station.w-2.,camera.station.w,
        abs(dot(local.xz,vec2f(camera.platform.y,-camera.platform.x)))));
    let veil=vec3f(.85,.93,1.)*opening*day*(.65+.5*dust);
    return vec4f((light*o.tint+vec3f(gleam)+veil)*camera.right.w,.12+.54*grazing+.065*dust);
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
    let mapped=o.flags>=64u && o.flags<=78u;
    // World-space derivatives keep the mip level continuous across the
    // five-metre mesh segments, even when the streaming window changes.
    let dx=dpdx(o.world);
    let dy=dpdy(o.world);
    let pavingX=dpdx(o.coachLocal);
    let pavingY=dpdy(o.coachLocal);
    if(o.flags>=80u && o.flags<=83u){
        // Coach-local lighting stays in register with the fluorescent rows
        // during curves, tunnels and direction changes.
        let local=o.coachLocal.xyz;
        let x=abs(local.x);
        let y=local.y;
        let run=local.z;
        let door=min(abs(abs(run)-camera.coach.z),abs(abs(run)-camera.coach.w));
        let entrance=1.-smoothstep(.56,.99,door);
        let wash=.52+.21*n.y;
        let cove=.38*exp(-pow(abs(x-.6)/.32,2.));
        let shade=1.-.79*smoothstep(.68,1.18,x)*(1.-smoothstep(1.14,1.68,y))*(1.-.8*entrance);
        let daylight=(1.-camera.mode.x)*(1.-camera.mode.y);
        let window=daylight*(.5+.5*cos(run*2.66))*smoothstep(.4,1.2,x);
        let bounce=vec3f(.095,.135,.19)*window;
        // Riders share fluorescent light, not the trim's wear and floor scuffs.
        if(o.coachLocal.w<0.){
            return vec4f(o.tint*(vec3f(.93,.97,1.)*(wash+cove)*shade+bounce),1.);
        }
        // Use interpolated coach coordinates, not world or screen space.
        // Offset the grain per car so the dirt travels with the consist.
        let q=vec2f(local.x+.63*y,run+.47*y)+o.coachLocal.w*vec2f(7.31,13.6);
        let footprint=max(length(dx),length(dy));
        let close=1.-smoothstep(.003,.022,footprint);
        let fleck=(noise(q*165.)-.5)*close;
        let patina=noise(q*3.7)*.65+noise(q*14.3)*.35;
        let edge=smoothstep(1.23,1.475,x);
        let floor=y<1.195 && abs(n.y)>.75;
        var surface=o.tint*(.93+.13*patina+.085*fleck);
        var polish=0.;
        if(floor){
            let path=1.-smoothstep(.22,.79,x+.18*(patina-.5));
            let traffic=max(path,entrance);
            let dust=(edge*.58+.28*smoothstep(.65,1.,x))*(1.-.78*entrance);
            // Shoe scuffs cut across the mop direction at the doorways.
            let grain=noise(q*vec2f(24.,4.));
            let drag=noise(vec2f(q.x+q.y*.37,q.y)*vec2f(105.,6.));
            let scuff=smoothstep(.73,.94,drag)*smoothstep(.46,.79,grain)*close;
            let rub=traffic*(.28+.72*patina);
            surface=mix(surface,vec3f(.44,.43,.39),.24*rub);
            surface*=1.-.43*dust-.44*scuff-.18*(grain-.5)+.36*fleck;
            surface*=mix(vec3f(1.),vec3f(.93,.82,.68),dust);
            polish=rub;
        }else if(y<3.12){
            let lower=1.-smoothstep(1.17,1.58,y);
            let kick=lower*(.28+.72*patina)*edge;
            let drip=noise(vec2f(run*58.,y*3.2));
            let sill=exp(-pow(abs(y-1.93)/.065,2.))*edge;
            surface*=1.-.41*kick-.22*sill*drip;
            surface=mix(surface,vec3f(.29,.25,.18),.12*kick);
            if(x>.91 && y>1.45 && y<2.03 && entrance<.15){
                surface*=1.+.18*fleck;
            }
        }
        var cabin=surface*(vec3f(.93,.97,1.)*(wash+cove)*shade+bounce);
        if((o.flags&1u)!=0u){cabin=o.tint*3.2;}
        if((o.flags&2u)!=0u){
            let ray=reflect(-v,n);
            let shine=pow(saturate(ray.y),7.);
            let metal=pow(1.-saturate(dot(v,n)),3.);
            cabin+=vec3f(.22,.24,.25)*shine*(.55+.45*cos(run*3.14));
            cabin+=vec3f(.075,.09,.104)*metal*shade;
            if(floor && ray.y>.02){
                let hit=local.x+(local.x-o.roomSeed.y)*(3.24-y)*camera.coach.y/max(.1,camera.eye.y-o.world.y);
                let broad=exp(-pow(abs(abs(hit)-.57)/(.53-.21*polish),2.));
                cabin+=vec3f(.09,.105,.12)*broad*shade*(.55+polish);
            }
        }
        return vec4f(cabin,1.);
    }
    if(o.flags==78u){
        rough=.22;
    }else if(o.flags==76u){
        rough=.14;
    }else if(o.flags==74u || o.flags==75u){
        // Smooth printed acrylic. Its raised rim shades the upper
        // edge of the diffuser, even when the legend is backlit.
        rough=.26;
    }else if(o.flags>=70u && o.flags<=73u){
        // Hanyang: staggered glazed bricks, polished slabs and studded
        // warning blocks, in metres in the station's local frame.
        let axis=vec3f(camera.platform.y,0.,-camera.platform.x);
        let right=vec3f(camera.platform.x,0.,camera.platform.y);
        let vertical=select(right,vec3f(0.,1.,0.),o.flags==70u);
        let q=o.world-camera.station.xyz;
        let metres=vec2f(dot(q,axis),dot(q,vertical));
        let pixel=max(vec2f(.0001),abs(vec2f(dot(dx,axis),dot(dx,vertical)))+abs(vec2f(dot(dy,axis),dot(dy,vertical))));
        if(o.flags==73u){
            rough=.12;
            albedo*=.76+.35*noise(metres*84.);
        }else if(o.flags==72u){
            let radial=length(fract(metres/.06)-.5);
            let cap=1.-smoothstep(.17,.27,radial);
            albedo*=mix(.78,1.04,cap);
            albedo+=vec3f(.03,.034,.079);
            rough=.68;
        }else{
            let brick=o.flags==70u;
            let size=select(vec2f(.42),vec2f(.315,.124),brick);
            var uv=(metres-vec2f(0.,select(0.,.006,brick)))/size;
            if(brick){uv.x+=.5*floor(uv.y);}
            let edge=(.5-abs(fract(uv)-.5))*size;
            let joint=1.-smoothstep(vec2f(.0022),vec2f(.0042)+pixel*.48,edge);
            let filtered=joint*(1.-smoothstep(vec2f(.008),vec2f(.036),pixel));
            let grout=max(filtered.x,filtered.y);
            let variation=hash(floor(uv));
            let fleck=noise(metres*115.)-.5;
            if(brick){
                // Uneven bedding and eased edges break a lamp reflection
                // into individual glazed faces.
                let bevel=(1.-smoothstep(vec2f(.001),vec2f(.006),edge))*sign(.5-fract(uv));
                let tilt=vec2f(variation,hash(floor(uv)+vec2f(17.,8.)))-.5;
                let ripple=vec2f(noise(metres*14.),noise(metres*19.+7.))-.5;
                let bend=(bevel*.032+tilt*.024+ripple*.012+fleck*.003)*(1.-smoothstep(7.,15.,d));
                n=normalize(face+axis*bend.x+vertical*bend.y);
            }
            albedo*=mix(.87,1.06,variation)*(1.-grout*select(.26,.98,brick))+
                fleck*select(.41,.085,brick)*(1.-smoothstep(.005,.028,length(pixel)));
            rough=select(.46,.28,brick)+variation*.08+grout*.18;
        }
    }else if(mapped){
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
        // As in materials.ts, modulate the finish by the roughness map.
        // Leave a matte floor for porous cast concrete, gravel and slab.
        let finish=array<f32,5>(.47,.55,.94,.94,.94)[layer];
        rough=clamp(colour.a*finish,select(.72,.18,layer<2),.96);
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
    let bay=(1.-smoothstep(camera.station.w-2.,camera.station.w+1.,abs(along)))*
        (1.-smoothstep(halfWidth,halfWidth+.2,abs(across)))*
        smoothstep(-.7,0.,delta.y);
    let room=bay*(1.-smoothstep(6.55,6.85,delta.y));
    let campus=camera.platform.w!=0.;
    let enclosed=room*select(tunnel,1.,campus);
    let eastHall=campus && across*camera.platform.w < -3.5 && delta.y<4.32;
    let lightDist=abs(across)-camera.platform.z;
    // Open sheds admit diffuse sky from the sides and ends rather
    // than overhead. Remove only the blocked hemisphere: the shadow
    // map still controls direct sunlight through gaps in the trusses.
    let shelter=select(bay,0.,campus)*day*(1.-smoothstep(6.45,7.55,delta.y));
    if(shelter>0.){
        let outward=dot(n.xz,camera.platform.xy)*sign(across);
        let end=smoothstep(camera.station.w-14.,camera.station.w,abs(along));
        let high=smoothstep(3.4,6.8,delta.y);
        let side=smoothstep(-3.,2.,lightDist)*(.5+.5*outward);
        let access=.65+.42*side+.27*end-.34*high;
        // High glazing diffuses the beam; retain the shadows of mullions
        // without lighting the floor like bare pavement.
        let glazing=smoothstep(-2.,.8,lightDist)*(1.-end)*saturate(face.y);
        irradiance-=shelter*(ambient*(1.-exposed)*(1.-access)+.62*glazing*(main-ambient));
    }
    // Open canopies: light the deck beneath the strips, fading towards
    // the tracks. Keep upward-facing roof surfaces out of the spill.
    if(!campus && night>0. && room>0.){
        let deck=smoothstep(-3.35,-1.5,lightDist)*smoothstep(.1,1.,delta.y);
        let below=1.-smoothstep(5.6,6.35,delta.y)*saturate(n.y);
        let strip=(.63+.37*n.y)/(1.+.24*lightDist*lightDist);
        irradiance+=vec3f(.48,.51,.46)*strip*deck*below*room*night;
    }
    if(enclosed>0.){
        let window=select(0.,day*smoothstep(-2.,halfWidth,across*camera.platform.w),campus);
        let falloff=1./(1.+lightDist*lightDist*.23);
        let fixture=vec3f(0.62,0.68,0.66)*falloff*(.68+.32*n.y);
        let bounce=vec3f(.12,.125,.12)+vec3f(.29,.34,.39)*window;
        let contact=mix(.5,1.,smoothstep(0.,.55,halfWidth-abs(across)));
        var interior=(fixture+bounce)*mix(1.,contact,saturate(n.y))+vec3f(.68,.61,.5)*sunlit*window;
        if(eastHall){
            let crossLight=pow(.5+.5*cos((along*camera.platform.w+3.)*.654498),4.);
            let fall=1.-smoothstep(5.6,8.,abs(across));
            let pool=.30+.22*fall+.17*crossLight;
            interior=vec3f(1.,1.045,1.12)*pool*(.82+.18*n.y);
            if(o.flags==71u){
                // Diffuse falloff from the overhead trough, including
                // occlusion beneath the two-seat sets and wall junction.
                let transverse=abs(across);
                let south=along*camera.platform.w;
                let gap=abs(fract((south+63.185)/40.+.5)-.5)*40.;
                let underBench=(1.-smoothstep(1.52,1.98,gap))*smoothstep(6.56,7.18,transverse);
                let bounce=mix(vec3f(1.36,1.27,1.42),vec3f(.49,.43,.29),smoothstep(4.58,7.22,transverse));
                interior*=bounce*(1.-.9*underBench);
                let aisle=exp(-pow(abs(transverse-4.88)/.39,2.));
                interior+=vec3f(.32,.38,.73)*aisle;
                // A matte perimeter along the roughened wall side.
                let border=smoothstep(5.25,6.51,transverse);
                interior*=mix(vec3f(1.),vec3f(1.02,.98,.84),border);
                // Spill from the raised stair opening, occluded on the
                // wall side by the cheek of the stair.
                let stair=exp(-pow(abs(south+54.)/7.,2.));
                interior*=mix(vec3f(1.),vec3f(.6,.56,.52),stair*smoothstep(5.5,7.3,transverse));
                interior+=stair*aisle*vec3f(1.08,1.25,1.65);
                interior*=1.-.115*smoothstep(0.,.65,n.y)*smoothstep(.23,.5,v.y);
                let wear=noise(delta.xz*3.)-.5;
                interior*=1.+.094*wear;
                let riser=exp(-pow(abs(south+55.)/2.2,2.));
                interior*=1.-riser*.26;
                interior*=1.-.28*smoothstep(5.91,7.29,transverse)*stair;
            }
            if(o.flags==70u){
                // The glazed brick picks up cooler, broken reflections
                // of the long fittings across the hall.
                let glaze=smoothstep(.52,.9,noise(o.world.zy*vec2f(.67,1.7)));
                interior+=vec3f(.07,.085,.088)*glaze;
                interior*=vec3f(1.08,1.065,1.);
                interior*=.59+.41*smoothstep(0.,1.1,4.09-delta.y);
                let chairDistance=abs(fract((along*camera.platform.w+63.185)/40.+.5)-.5)*40.;
                interior*=1.-.82*(1.-smoothstep(1.51,2.1,chairDistance))*(1.-smoothstep(1.18,1.56,delta.y));
                let signDistance=abs(fract((along*camera.platform.w+64.)/40.+.5)-.5)*40.;
                let rimDistance=length(vec2f(max(0.,signDistance-.66),delta.y-2.72));
                interior*=.37+.63*smoothstep(.28,.4,rimDistance);
                let reveal=abs(fract((along*camera.platform.w+58.48)/40.+.5)-.5)*40.;
                interior*=.44+.56*smoothstep(2.,3.9,reveal);
                interior*=1.-.41*(1.-smoothstep(1.2,1.44,delta.y));
            }
        }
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
    if(o.flags==86u || o.flags==88u){
        // Rain tracks and accumulated dust stay fixed to the station.
        let q=o.world.xz;
        let grime=noise(q*3.7+o.world.y*.35)*noise(q*23.+o.world.y*1.7);
        let skyLight=(.18+.42*day)*vec3f(.89,.95,1.);
        if(o.flags==88u){
            lit=albedo*(skyLight+.37*irradiance)*(1.-.32*grime);
        }else{
            let sheen=panorama(reflect(-v,n),3.8,tunnel);
            lit=(lit+.16*skyLight*albedo+.085*sheen)*(1.-.29*grime);
        }
    }
    if(o.flags==84u || o.flags==85u){
        // Brushed sheet and printed film share the waviness of the skin,
        // but only the bare metal has a strong directional reflection.
        let panel=o.coachLocal.zy+vec2f(o.coachLocal.w*13.,0.);
        let grain=noise(panel*vec2f(4.,32.));
        let fine=noise(panel*vec2f(7.,144.))-.5;
        let local=1.-smoothstep(.005,.04,max(length(dx),length(dy)));
        let waviness=noise(panel*vec2f(2.7,1.8))-.5;
        let r=reflect(-v,normalize(n+vec3f(0.,.068*waviness+.033*(grain-.5),0.)));
        let sky=panorama(r,3.2+.8*grain,max(tunnel,enclosed));
        let metallic=select(.09,.38,o.flags==84u);
        let soil=(1.-smoothstep(1.1,1.53,panel.y))*(.18+.15*grain);
        let brush=.94+.065*(grain-.5)+.11*fine*local-soil;
        let satin=exp(-pow(abs(panel.y-2.02+.13*waviness)/.28,2.));
        let seam=abs(abs(panel.y-2.42)-.5);
        let drip=(1.-smoothstep(.01,.25,seam))*noise(panel*vec2f(87.,3.));
        let shade=1.-.29*drip-.33*smoothstep(3.05,3.35,panel.y);
        lit=(lit*.77+metallic*(.11*albedo+min(sky,vec3f(.68))*.39+.095*satin))*brush*shade;
    }
    if(o.flags==74u || o.flags==75u){
        let height=delta.y-2.77;
        let rim=smoothstep(.11,.23,height);
        let light=select(.52,.95,o.flags==75u);
        lit=albedo*light*(1.-.49*rim)+vec3f(.008,.02,.025);
    }
    if(o.flags==76u){
        let yellow=albedo.b<.09 && albedo.r>.85;
        let sheen=noise(o.world.zy*vec2f(9.,3.));
        let paper=noise(o.world.zy*vec2f(75.,40.));
        lit=mix(lit,vec3f(.5,.56,.79),.19*sheen)*(.73+.46*paper);
        if(yellow){lit+=vec3f(.71,.76,.047);}
    }
    if(mapped){
        let r=reflect(-v,n);
        let fresnel=0.04+0.72*pow(1.-saturate(dot(v,n)),5.);
        let specular=pow(saturate(dot(r,sun)),mix(180.,8.,rough));
        var reflected=ambient*day;
        if(o.flags==64u && shelter>0. && r.y>0.){
            // Polished granite catches a broad band of daylight down the
            // aisle. The parapet masks it at the outer edge of the deck.
            let edge=1.-smoothstep(.45,4.2,lightDist);
            let opening=1.-smoothstep(.04,.19+.32*rough,r.y);
            let wear=noise(vec2f(across*3.2,along*.47));
            reflected=mix(reflected,vec3f(.78,.85,.96)*(.16+(.29+.33*wear)*opening)*edge,shelter);
        }
        lit+=fresnel*(1.-rough)*(reflected+sunlit*day*specular*vec3f(3.1,2.8,2.5));
        if(o.flags==78u){
            // The glazed seat reflects the soffit along its crown, while
            // the end straps occlude the cool wash at either end.
            let run=abs(fract((along*camera.platform.w+63.185)/40.+.5)-.5)*40.;
            let edge=abs(abs(run-.935)-.74);
            let wash=.73+.37*smoothstep(.015,.18,edge);
            lit=albedo*wash;
            if(r.y>.04){
                let hit=delta.xz+r.xz*((4.08-delta.y)/r.y);
                let lateral=abs(dot(hit,camera.platform.xy));
                let south=dot(hit,vec2f(camera.platform.y,-camera.platform.x))*camera.platform.w;
                let beam=exp(-pow(abs(lateral-4.45)/.27,2.));
                lit+=vec3f(.54,.66,.83)*beam*(1.-smoothstep(.5,1.,troughDistance(south)));
            }
        }
        if((o.flags==71u || o.flags==73u) && camera.forward.w>0.){
            let uv=o.clip.xy/vec2f(camera.forward.w,camera.up.w);
            let radius=select(vec2f(.012,.043)*(.7+rough),vec2f(.001,.003),o.flags==73u);
            var mirrorLight=textureSampleLevel(floorView,filtered,uv,0.).rgb*2.;
            for(var j=0;j<14;j++){
                let angle=f32(j)*2.39996;
                let offset=radius*sqrt((f32(j)+.5)/14.)*vec2f(cos(angle),sin(angle));
                mirrorLight+=textureSampleLevel(floorView,filtered,uv+offset,0.).rgb;
            }
            let weight=select(min(.3,.12+.26*fresnel),.51,o.flags==73u);
            lit=mix(lit,mirrorLight/16.*vec3f(.94,1.,1.12),weight);
        }
        if((o.flags==70u || o.flags==76u) && r.y>.025){
            // A shallow bevel breaks the highlight at each course.
            let t=(4.08-delta.y)/r.y;
            let hit=delta.xz+t*r.xz;
            let reflectedX=abs(dot(hit,camera.platform.xy));
            let reflectedZ=dot(hit,vec2f(camera.platform.y,-camera.platform.x))*camera.platform.w;
            let lamp=troughDistance(reflectedZ);
            let strip=exp(-pow(abs(reflectedX-4.45)/(.09+.01*t),2.))*(1.-smoothstep(.52,.86,lamp));
            let crossZ=abs(fract((reflectedZ+3.)/9.6+.5)-.5)*9.6;
            let transverse=exp(-pow(crossZ/(.1+.014*t),2.))*(1.-smoothstep(.56,.78,abs(reflectedX-5.69)));
            let bevel=fract((delta.y-.006)/.124);
            let glaze=select(smoothstep(.03,.14,bevel)*(1.-smoothstep(.85,.97,bevel)),1.,o.flags==76u);
            lit+=vec3f(.69,.83,1.14)*(strip+transverse)*glaze*(1.-smoothstep(5.,19.,t));
            // Glazed tile also catches the broad reflection of the white
            // enamel screen-door header below the recessed lamp row.
            let span=(abs(across)-3.87)/max(.08,abs(dot(r.xz,camera.platform.xy)));
            let headerY=delta.y+r.y*span;
            let header=exp(-pow(abs(headerY-3.68)/.27,2.));
            let projectedZ=dot(delta.xz+span*r.xz,vec2f(camera.platform.y,-camera.platform.x))*camera.platform.w;
            let glint=exp(-pow(abs(headerY-3.57)/.095,2.))*exp(-pow(troughDistance(projectedZ)/.8,2.));
            lit+=(vec3f(.034,.041,.061)*header+vec3f(.34,.39,.52)*glint)*glaze;
            if(o.flags==76u){
                let seam=abs(fract((reflectedZ+.6)/5.+.5)-.5)*5.;
                lit+=vec3f(.42,.47,.7)*header*(.48+.52*smoothstep(.05,.12,seam));
                // Reflect the illuminated aisle signage in the case glazing.
                let boardT=(3.92-delta.y)/r.y;
                let signPos=delta.xz+r.xz*boardT;
                let signZ=dot(signPos,vec2f(camera.platform.y,-camera.platform.x))*camera.platform.w;
                let signX=abs(dot(signPos,camera.platform.xy));
                let panel=(1.-smoothstep(.48,1.1,abs(signZ+53.5)))*(1.-smoothstep(1.2,1.46,abs(signX-6.1)));
                lit=mix(lit,vec3f(.92,.65,.045),.73*panel);
            }
        }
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
    if((o.flags==13u || o.flags==14u) && d<260.){
        // Invert the quad UV Jacobian for its dimensions in metres, including
        // on rotated streets. Never orient the wear to the screen or north.
        let area=max(abs(pavingX.x*pavingY.y-pavingY.x*pavingX.y),1e-12);
        let widthEstimate=length(pavingX.zw*pavingY.y-pavingY.zw*pavingX.y)/area;
        // Use the two actual sidewalk widths (k2_seongsu_streets, hanyang).
        // A derivative-only frame magnifies rounding at millimetre joints.
        let walkWidth=select(1.64,2.56,widthEstimate>2.);
        let widthM=select(widthEstimate,walkWidth,o.flags==14u);
        let lateralM=o.coachLocal.x*widthM;
        let offset=o.coachLocal.zw-(o.roomSeed-camera.eye.xz);
        let p=vec2f(lateralM,sqrt(max(0.,dot(offset,offset)-lateralM*lateralM)));
        let size=vec2f(widthM,length(pavingX.zw*pavingY.x-pavingY.zw*pavingX.x)/area);
        let pixel=(abs(pavingX.xy)+abs(pavingY.xy))*size;
        let footprint=max(pixel.x,pixel.y);
        let near=1.-smoothstep(120.,260.,d);
        let q=o.world.xz;
        let age=(noise(q*.31)-.5)*(1.-smoothstep(.65,1.6,footprint));
        var grit=0.;
        if(footprint<.018){
            grit=(noise(q*56.)-.5)*(1.-smoothstep(.004,.018,footprint));
        }
        if(o.flags==14u){
            // Staggered 200 x 400 mm blocks, occasional charcoal replacements.
            // Preserve joint coverage as the 5 mm gap becomes subpixel.
            var tile=p/vec2f(.2,.4);
            tile.y+=.5*(floor(tile.x)%2.);
            let edge=(.5-abs(fract(tile)-.5))*vec2f(.2,.4);
            let span=max(pixel,vec2f(.003));
            let joint=saturate((.0025+.5*span-edge)/span)*min(vec2f(1.),.005/span);
            let resolved=1.-smoothstep(.045,.13,footprint);
            let block=hash(floor(tile));
            let tone=.21*(block-.5)-select(0.,.32,block<.045);
            let mortar=max(joint.x,joint.y);
            let finish=1.+.14*age+.28*grit+resolved*(tone-.65*mortar);
            lit*=mix(vec3f(1.),vec3f(.84,.90,1.)*finish,near);
        }else{
            // Match street-finish.ts: 31 cm shoulders and 1.66 m wheel gauge.
            let width=max(1.,size.x-.62);
            let lane=width/max(1.,round(width/3.25));
            let lateral=abs(fract((p.x-.31)/lane)-.5)*lane;
            let wear=(1.-smoothstep(.10,.51,abs(lateral-.83+.09*age)))*
                (1.-smoothstep(.16,.72,pixel.x));
            // Sparse saw-cut repairs; the dark bitumen border is narrower
            // than the fresh mix and vanishes first at oblique angles.
            let cell=p/vec2f(3.1,7.3);
            // Both triangles of Mesh::quad start at the same flat vertex.
            let seed=hash(floor(cell)+floor(o.roomSeed));
            let edge=abs(fract(cell)-.5)*vec2f(3.1,7.3)-vec2f(.68,1.46);
            let cut=max(edge.x,edge.y)+.065*age;
            let blur=.018+.5*footprint;
            let coverage=smoothstep(.78,.94,seed)*(1.-smoothstep(.22,.8,footprint));
            let repair=coverage*(1.-smoothstep(-blur,blur,cut));
            let seal=coverage*(1.-smoothstep(.012,.025+blur,abs(cut)))*min(1.,.036/blur);
            let stain=(noise(q*1.7)-.5)*(1.-smoothstep(.12,.35,footprint));
            let finish=.32*age+.15*stain+.59*grit-.17*wear-.23*repair-.36*seal;
            lit*=mix(vec3f(1.),vec3f(.93,.89,.86)*(1.+finish),near);
            let grazing=pow(1.-saturate(dot(n,v)),5.);
            lit+=ambient*day*exposed*near*(.16+.08*wear+.1*repair)*(.014+.10*grazing);
        }
    }else if(o.flags==12u && d<260.){
        // Unmarked paving, including paths and parking, has no lane wear.
        let footprint=max(length(dx),length(dy));
        let age=noise(o.world.xz*.31)-.5;
        let grit=(noise(o.world.xz*56.)-.5)*(1.-smoothstep(.004,.018,footprint));
        lit*=1.+(.21*age+.46*grit)*(1.-smoothstep(120.,260.,d));
    }
    // Use world coordinates so streaming a new mesh does not shift the
    // soil pattern. Attenuate fine variation before it starts to shimmer.
    if(o.flags==16u && d<680.){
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
    if(eastHall && enclosed>.1){
        if(o.flags==1u && delta.y>3.95 && delta.y<4.15){
            lit*=vec3f(5.3,5.8,7.2);
        }
        // Light leaks along the white upper return of the doors and
        // across the lacquered ceiling beside each fluorescent fitting.
        let x=abs(across);
        let lamp=troughDistance(along*camera.platform.w);
        let offset=vec3f(x-4.45,delta.y-4.08,max(0.,lamp-.75));
        let spill=.105/(.075+dot(offset,offset)*2.4);
        if(n.y < -.85 && delta.y>3.9 && o.flags==0u){
            lit*=mix(vec3f(.54,.49,.5),vec3f(.79,.72,.66),smoothstep(5.25,7.5,x));
        }
        lit+=vec3f(.75,.87,1.2)*spill*albedo;
        // White enamel header receives the adjacent lamp directly, plus
        // its virtual image across the folded return at grazing angles.
        if(x<4.32 && delta.y>3.32 && delta.y<4.1 && abs(n.y)<.25){
            let r=reflect(-v,n);
            let t=(4.09-delta.y)/max(.01,r.y);
            let z=along+t*dot(r.xz,vec2f(camera.platform.y,-camera.platform.x));
            let strip=troughDistance(z*camera.platform.w);
            let distance=abs(dot(delta.xz+t*r.xz,camera.platform.xy))-4.45;
            let gleam=exp(-pow(abs(distance)/.21,2.))*(1.-smoothstep(.66,1.08,strip));
            lit+=vec3f(.77,.86,1.)*(albedo*(.49+spill)+gleam*3.25);
        }
    }
    // Explicit reflective finishes only. Material 86 already handles
    // brushed steel above; its low bits aren't generic reflection flags.
    if(o.flags==2u || o.flags==3u || glazing(o.flags)){
        let reflection=reflect(-v,n);
        let window=glazing(o.flags);
        let grain=noise(vec2f(o.world.x+o.world.z,o.world.y*36.))-.5;
        rough=select(.33+.12*grain,.12,window);
        let grazing=pow(1.-saturate(dot(n,v)),5.);
        let fresnel=mix(select(.18,.06,window),.74,grazing);
        let env=panorama(reflection,rough*8.,max(tunnel,enclosed));
        let gleam=pow(saturate(dot(reflection,sun)),7./(rough*rough));
        let cover=shelter*(1.-exposed);
        let rim=abs(dot(reflection.xz,camera.platform.xy));
        let bounce=vec3f(.47,.52,.6)*smoothstep(.65,1.,rim);
        lit*=1.-fresnel*day;
        lit+=mix(env,env*.23+bounce,cover)*fresnel;
        lit+=vec3f(1.,.92,.8)*gleam*day*sunlit;
    }
    if(glazing(o.flags) && night>0.){
        // Flat frame from the first vertex, shared by both triangles.
        // Ribbons split into rooms in metres; near panes stay intact.
        let axes=facade_axes(o.normal);
        let footprint=abs(dot(dx.xz,axes.zw))+abs(dot(dy.xz,axes.zw));
        let room=window_light(o.facade,o.normal,o.world,o.uv,(o.flags&1u)!=0u,o.flags>=10u,footprint);
        // Interior light crosses the glass the reflection did not take.
        let grazing=pow(1.-saturate(dot(n,v)),5.);
        lit+=room*night*(1.-mix(.06,.74,grazing));
    }
    if(o.flags==8u){
        let q=o.world.xz;
        let p=mat2x2f(.94,-.342,.342,.94)*q;
        let phase=camera.water.z;
        // Retire each wave train separately as the projected footprint grows.
        let pixel=length(abs(dx.xz)+abs(dy.xz));
        let chop=(noise(p*vec2f(2.1,5.4)+phase*vec2f(.35,-1.38))-.5)
            *(1.-smoothstep(.07,.55,pixel));
        let wave=(noise(q*vec2f(1.6,.69)+phase*vec2f(-.82,.24))-.5)
            *(1.-smoothstep(.3,1.9,pixel));
        let swell=(noise(p*vec2f(.18,.43)+phase*vec2f(-.12,.33))-.5)
            *(1.-smoothstep(1.3,10.,pixel));
        let wind=(noise(p*vec2f(.016,.105)+phase*vec2f(.028,-.165))-.5)
            *(1.-smoothstep(9.,65.,pixel));
        let slope=.49*chop+.46*wave+.29*swell+.17*wind;
        let surface=normalize(vec3f(.048*(wave-chop),1.,.14*slope));
        let rayOut=reflect(-v,surface);
        let glint=pow(max(0.,dot(rayOut,sun)),180.);
        let sky=mix(horizon(),panorama(rayOut,3.,0.),smoothstep(0.,.32,rayOut.y));
        let grazing=pow(1.-saturate(abs(v.y)+.26*slope),4.);
        let body=lit*vec3f(.62,.52,.43);
        var open=mix(body,sky*vec3f(.28,.34,.39),.09+.57*grazing);
        // Urban skyglow on the open river: a dim grey sheen between the
        // reflected lights, strongest at grazing angles.
        open+=horizon()*camera.mode.x*(1.-tunnel)*(.06+.5*grazing);
        lit=open;
        if(camera.water.x>0. && abs(o.world.y-camera.water.w)<.03){
            let projected=camera.water_clip*vec4f(-view,1.);
            let uv=.5+vec2f(.5,-.5)*projected.xy/max(.001,projected.w);
            // Distort mostly vertically to keep each light over its own pier.
            let centre=uv+vec2f(.009*(wave-chop),.115*slope);
            let spread=vec2f(.001,.004+.016*abs(swell));
            // Fade before any distorted tap can smear a clamped border texel.
            let edge=min(min(uv,1.-uv),min(centre,1.-centre)-spread);
            let mask=smoothstep(0.,.045,min(edge.x,edge.y));
            let city=.5*textureSampleLevel(floorView,filtered,centre,0.)
                +.25*textureSampleLevel(floorView,filtered,centre+spread,0.)
                +.25*textureSampleLevel(floorView,filtered,centre-spread,0.);
            let reflected=body*city.a*.52+city.rgb*vec3f(.46,.54,.59);
            lit+=(reflected-open*city.a)*mask*(.39+.49*grazing);
        }
        lit*=1.+.63*slope;
        lit+=vec3f(1.6,1.4,1.3)*glint*day*exposed;
    }
    // Keep distant relief visible in clear daylight. Close haze gives
    // depth to city blocks while the second term fades the 12 km apron.
    let air=mix(0.000152,0.00026,night);
    let depth=d*mix(air,0.0039,tunnel)+0.32*(1.-exp(-d/870.));
    let fade=1.-exp(-pow(depth,1.45));
    let fog=mix(horizon(),vec3f(0.013,0.016,0.021),tunnel);
    if(eastHall && enclosed>.1){
        // Veiling luminance from successive lit bays. Avoid a black
        // horizon at the far, open end of the hall in daylight.
        let haze=day*enclosed*(1.-exp(-.0028*max(0.,d-8.)));
        lit=mix(lit,vec3f(.56,.64,.91),haze);
    }
    return vec4f(mix(lit,fog,fade)*camera.right.w,1.);
}
