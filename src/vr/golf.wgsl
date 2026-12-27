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
    // X-ray the ball through covered passages. Keep the true stereo rays
    // and relative depth across the sphere, lifting only its depth range.
    if all(view.scope == vec4f(0.)) && color.x >= 2. {
        return Out(vec4f(xy,(depth-.035)*.5,depth),color-vec3f(2,0,0),depth,color.yz,delta);
    }
    return Out(vec4f(xy,depth-.035,depth),color,depth,color.yz,delta);
}
@fragment fn fs(v:Out)->@location(0) vec4f{
    if view.scope.w > 0. { return vec4f(v.color, length(v.ray)); }
    if view.scope.z > 0. {
        // Average across the projected pixel to soften distant lane markings.
        let dx=dpdx(v.uv)*.25;
        let dy=dpdy(v.uv)*.25;
        if v.color.x >= 0. { return vec4f(v.color,1.); }
        let ink=textureSampleLevel(board,linear,v.uv-dx-dy,0.)+
                textureSampleLevel(board,linear,v.uv+dx-dy,0.)+
                textureSampleLevel(board,linear,v.uv-dx+dy,0.)+
                textureSampleLevel(board,linear,v.uv+dx+dy,0.);
        if v.color.x < -2. {
            // Wet varnish on the pooled liquid. Keep the colour and markings
            // underneath the moving reflection, even at grazing angles.
            let ray=normalize(v.ray);
            let shine=pow(max(0.,dot(reflect(ray,vec3f(0,1,0)),normalize(vec3f(-.3,.5,-.8)))),48.);
            let fresnel=pow(1.-abs(ray.y),4.);
            return vec4f(ink.rgb*.25+vec3f(.78,.9,1.)*(.34*shine+.23*fresnel),1.);
        }
        return vec4f(ink.rgb*(-.25*v.color.x),1.);
    }
    var color=v.color;
    if view.scope.y > 0. {
        // Dissolve distant spans and anything that would pass through the seat.
        let radius=length(v.ray+view.eye.xyz-vec3f(0,-.14,-1.45));
        let fade=1.-smoothstep(1.02,1.28,radius);
        if color.x>1.5 {
            let size=vec2i(textureDimensions(board));
            let pixel=min(vec2i(marbleSkyUV(normalize(v.ray))*vec2f(size)),size-1);
            color=marbleGlass(color-vec3f(2.,0.,0.),textureLoad(board,pixel,0).rgb);
        }
        if color.x < -2.5 {
            let material=floor((-2.5-color.x)*.5);
            let spin=(-3.-2.*material-color.x)*6.2831853;
            let ray=vec3f(v.ray.x,dot(v.ray.yz,vec2f(-.6,.8)),dot(v.ray.yz,vec2f(.8,.6)));
            return iceReflection(color.yz,ray,spin,material)*fade;
        }
        // Darken paving and markings together beneath each marble.
        if color.x<0. {
            return vec4f(.031,.071,.161,1.)*(color.y*fade);
        }
        return vec4f(color,1.)*fade;
    }
    if color.x<0. {
        color=textureLoad(board,vec2i(v.uv*vec2f(textureDimensions(board))),0).rgb;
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
