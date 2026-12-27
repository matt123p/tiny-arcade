struct View {
    rotation: vec4f,
    eye: vec4f,
    slopes: vec4f,
    sky: vec4f,
    scope: vec4f,
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var board: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;
struct Out {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
    @location(1) range: f32,
    @location(2) uv: vec2f,
    @location(3) ray: vec3f,
}
@vertex fn vs(@location(0) p:vec3f,@location(1) color:vec3f)->Out{
    let q=view.rotation;
    let delta=vec3f(p.x,p.z,-p.y)-view.eye.xyz;
    let camera=delta+2.*cross(q.xyz,cross(q.xyz,delta)-q.w*delta);
    let depth=-camera.z;
    let lo=view.slopes.xw;
    let hi=view.slopes.yz;
    let xy=(2.*camera.xy-depth*(hi+lo))/(hi-lo);
    return Out(vec4f(xy,depth-.035,depth),color,depth,color.yz,delta);
}
@fragment fn fs(v:Out)->@location(0) vec4f{
    if view.scope.z > 0. {
        // Average across the projected pixel to soften distant lane markings.
        let dx=dpdx(v.uv)*.25;
        let dy=dpdy(v.uv)*.25;
        if v.color.x >= 0. { return vec4f(v.color,1.); }
        let ink=textureSampleLevel(board,linear,v.uv-dx-dy,0.)+
                textureSampleLevel(board,linear,v.uv+dx-dy,0.)+
                textureSampleLevel(board,linear,v.uv-dx+dy,0.)+
                textureSampleLevel(board,linear,v.uv+dx+dy,0.);
        return vec4f(ink.rgb*(-.25*v.color.x),1.);
    }
    var color=v.color;
    if color.x<0. {
        color=textureLoad(board,vec2i(v.uv*vec2f(textureDimensions(board))),0).rgb;
    }
    if view.scope.y > 0. {
        // Dissolve distant spans and anything that would pass through the seat.
        let radius=length(v.ray+view.eye.xyz-vec3f(0,-.14,-1.45));
        return vec4f(color,1.-smoothstep(1.02,1.28,radius));
    }
    if view.scope.x > 0. {
        // Intersect each eye ray with the tank-fixed circular sight aperture.
        let at = (1.4 + view.eye.z) / -v.ray.z;
        if at <= 0. || length(view.eye.xy + at * v.ray.xy) > 1.04 { discard; }
    } else {
        color=mix(color,view.sky.xyz,smoothstep(9.,60.,v.range)*.79);
    }
    color *= view.eye.w;
    if view.sky.w>0. {color=pow(color,vec3f(2.2));}
    return vec4f(color,1.);
}
