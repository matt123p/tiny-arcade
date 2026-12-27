// Transmit only the scenery. The slab still occludes a falling marble.
fn marbleGlass(surface:vec3f, scenery:vec3f) -> vec3f {
    return mix(surface,scenery,.06);
}

// Cast the reflected sight line from the ice toward a unit sphere. Local
// axes are right, downhill and the track normal. Return premultiplied color.
fn iceReflection(offset:vec2f, ray:vec3f, spin:f32, material:f32) -> vec4f {
    let reflected=normalize(vec3f(ray.xy,-ray.z));
    let center=vec3f(-offset,1.);
    let along=dot(center,reflected);
    let closest=reflected*along-center;
    let r2=dot(closest,closest);
    if ray.z>=0. || along<=0. || r2>=1. {discard;}
    let n=closest-reflected*sqrt(1.-r2);
    var base=vec3f(.012,.33,.93);
    if material>1.5 {base=vec3f(1.,.71,.04);}
    else if material>.5 {base=vec3f(.96,.09,.25);}
    let axis=vec3f(cos(spin),0.,sin(spin));
    let mark=smoothstep(.92,.98,abs(dot(n,axis)));
    let glint=pow(max(0.,dot(n,normalize(vec3f(-.36,.92,-.16)))),30.);
    let color=mix(base*(.62+.38*n.y),vec3f(.95,1.,1.),max(mark,glint));
    let opacity=.49*(1.-smoothstep(.62,1.,r2))*(1.-.6*smoothstep(.5,2.7,length(offset)));
    return vec4f(color*opacity,opacity);
}
