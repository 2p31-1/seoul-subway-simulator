// The scene is linear half-float until this pass. Keep the control panel
// and HUD out of the optical effects and the camera's exposure response.
@group(0) @binding(0) var frame:texture_2d<f32>;
@group(0) @binding(1) var depth:texture_depth_multisampled_2d;
@group(0) @binding(2) var bilinear:sampler;
@group(0) @binding(3) var<uniform> projection:vec4f;

@vertex fn fullscreen(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    return vec4f(vec2f(f32((i<<1u)&2u),f32(i&2u))*2.-1.,0.,1.);
}

// Reverse infinite projection, near plane in projection.z. Opposed samples cancel
// the slope of a flat floor. Reject silhouette jumps, sky and distant city.
fn distance_at(pixel:vec2i,limit:vec2i)->f32 {
    return projection.z/max(.000001,textureLoad(depth,clamp(pixel,vec2i(0),limit),0));
}
fn contact(pixel:vec2i,size:vec2i)->f32 {
    let limit=size-1;
    let z=distance_at(pixel,limit);
    if(z>48.){return 1.;}
    let range=clamp(.095*z,.055,.52);
    // A resolved colour can mix the foreground with distant sky. Don't
    // darken the whole pixel based on just one covered MSAA sample.
    for(var sample=1;sample<4;sample++){
        let other=projection.z/max(.000001,textureLoad(depth,pixel,sample));
        if(abs(other-z)>range){return 1.;}
    }
    let radius=clamp(f32(size.y)*.04*projection.x*range/z,1.5,12.);
    let axis=array<vec2f,4>(vec2f(1.,0.),vec2f(0.,1.),vec2f(.45,.45),vec2f(.45,-.45));
    var sum=0.;
    for(var i=0;i<4;i++){
        let offset=vec2i(round(axis[i]*radius));
        let a=z-distance_at(pixel+offset,limit);
        let b=z-distance_at(pixel-offset,limit);
        let contribution=vec2f(a,b)/range;
        let weight=1.-smoothstep(vec2f(.65),vec2f(1.4),abs(contribution));
        sum+=saturate(dot(contribution,weight)*3.-.045);
    }
    return 1.-sum*.082*(1.-smoothstep(18.,48.,z));
}

@fragment fn develop(@builtin(position) p:vec4f)->@location(0) vec4f {
    let size=vec2i(textureDimensions(frame));
    let uv=p.xy/vec2f(size);
    let q=uv-.5;
    var rgb=textureLoad(frame,vec2i(p.xy),0).rgb*contact(vec2i(p.xy),size);
    // Compact highlight diffusion, limited to emissive fixtures and sun.
    let spacing=vec2f(1.65)/vec2f(size);
    for(var i=0;i<4;i++){
        let sign=vec2f(f32(i&1),f32(i>>1))*2.-1.;
        let light=textureSampleLevel(frame,bilinear,uv+spacing*sign,0.).rgb;
        rgb+=min(max(light-vec3f(.94),vec3f(0.)),vec3f(3.))*.022;
    }
    // Wide, dim falloff from bright recessed fittings; use samples
    // from the HDR frame, never the display-referred HUD.
    if(projection.y>0.){
        var veil=vec3f(0.);
        var nearby=vec3f(0.);
        for(var i=0;i<4;i++){
            let sign=vec2f(f32(i&1),f32(i>>1))*2.-1.;
            nearby+=textureSampleLevel(frame,bilinear,uv+sign*.78/vec2f(size),0.).rgb;
        }
        rgb=mix(rgb,nearby*.25,.39*projection.y);
        for(var i=0;i<12;i++){
            let a=f32(i)*2.39996;
            let offset=vec2f(cos(a),sin(a))*(.002+.001*f32(i));
            let sample=textureSampleLevel(frame,bilinear,uv+offset,0.).rgb;
            veil+=clamp(sample-.72,vec3f(0.),vec3f(2.4));
        }
        rgb+=veil*.014*projection.y;
    }
    rgb*=.83*(1.-.25*dot(q,q));
    // Same fitted film response as the web reference. Mix back some
    // luminance-preserving chroma so bright line colours remain legible.
    let mapped=rgb*(2.51*rgb+.03)/(rgb*(2.43*rgb+.59)+.14);
    let luma=dot(mapped,vec3f(.2126,.7152,.0722));
    var developed=mix(vec3f(luma),mapped,1.025);
    if(projection.y>0.){
        // A little fixed sensor texture in the midtones. Stable between
        // frames, with no temporal aliasing when the player is stopped.
        let grain=fract(52.982*fract(dot(p.xy,vec2f(.06711,.00584))))-.5;
        developed+=grain*(.006+.028*sqrt(luma))*projection.y;
    }
    return vec4f(saturate(developed),1.);
}
