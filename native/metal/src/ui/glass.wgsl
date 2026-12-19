// Composite the interface over the scene. Browsers blend and blur display
// values, so everything between the first and the last step is sRGB encoded.
struct Panel {
    rect:vec4f,
    // Radius, opacity and the size of the target.
    shape:vec4f,
    // Direction of a blur step in texels, and its standard deviation.
    blur:vec4f,
}
@group(0) @binding(0) var source:texture_2d<f32>;
@group(0) @binding(1) var bilinear:sampler;
@group(0) @binding(2) var<uniform> panel:Panel;
@group(0) @binding(3) var page:texture_2d<f32>;

struct At {
    @builtin(position) position:vec4f,
    @location(0) uv:vec2f,
}
@vertex fn screen(@builtin(vertex_index) i:u32)->At {
    let p=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return At(vec4f(p.x*2.-1.,1.-p.y*2.,0.,1.),p);
}
@vertex fn quad(@builtin(vertex_index) i:u32)->At {
    let corner=vec2f(f32(i&1u),f32(i>>1u));
    let size=panel.shape.zw;
    let uv=(panel.rect.xy+corner*panel.rect.zw)/size;
    return At(vec4f(uv.x*2.-1.,1.-uv.y*2.,0.,1.),uv);
}
fn encode(c:vec3f)->vec3f {
    return select(1.055*pow(max(c,vec3f(.0031308)),vec3f(1./2.4))-.055,c*12.92,c<=vec3f(.0031308));
}
fn decode(c:vec3f)->vec3f {
    return select(pow((c+.055)/1.055,vec3f(2.4)),c/12.92,c<=vec3f(.04045));
}
@fragment fn capture(v:At)->@location(0) vec4f {
    return vec4f(encode(textureLoad(source,vec2i(v.position.xy),0).rgb),1.);
}
// A quarter of the size: the average of sixteen texels in four samples.
// What the interface hides below a veil has no share in the blur: the last
// value is the part which is visible, and the colour is multiplied by it.
@fragment fn reduce(v:At)->@location(0) vec4f {
    let t=1./vec2f(textureDimensions(source));
    var c=vec4f(0.);
    for(var i=0;i<4;i++){
        let uv=v.uv+t*(vec2f(f32(i&1),f32(i>>1))*2.-1.);
        let seen=1.-textureSampleLevel(page,bilinear,uv*panel.rect.xy,0.).r;
        c+=vec4f(textureSampleLevel(source,bilinear,uv,0.).rgb,1.)*seen;
    }
    return c*.25;
}
@fragment fn smear(v:At)->@location(0) vec4f {
    let t=panel.blur.xy/vec2f(textureDimensions(source));
    let sigma=panel.blur.z;
    let reach=i32(ceil(sigma*3.));
    var c=textureSampleLevel(source,bilinear,v.uv,0.);
    var total=1.;
    for(var i=1;i<=reach;i++){
        let w=exp(-.5*f32(i*i)/(sigma*sigma));
        c+=w*(textureSampleLevel(source,bilinear,v.uv+t*f32(i),0.)+textureSampleLevel(source,bilinear,v.uv-t*f32(i),0.));
        total+=2.*w;
    }
    return c/total;
}
@fragment fn frost(v:At)->@location(0) vec4f {
    let half=panel.rect.zw*.5;
    let q=abs(v.position.xy-panel.rect.xy-half)-half+panel.shape.x;
    let d=length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.)-panel.shape.x;
    let cover=clamp(.5-d,0.,1.)*panel.shape.y;
    let c=textureSampleLevel(source,bilinear,v.uv,0.);
    return vec4f(min(c.rgb/max(c.a,1./255.),vec3f(1.)),cover);
}
@fragment fn compose(v:At)->@location(0) vec4f {
    let p=vec2i(v.position.xy);
    let ui=textureLoad(page,p,0);
    return vec4f(decode(textureLoad(source,p,0).rgb*(1.-ui.a)+ui.rgb),1.);
}
