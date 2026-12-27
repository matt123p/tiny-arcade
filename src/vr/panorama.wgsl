// Shared by the floating track and the surrounding room.
fn marbleSkyUV(d:vec3f)->vec2f {
    let azimuth=atan2(d.x,-d.z);
    return vec2f(.5+.5*sin(azimuth),clamp(.48-.62*asin(d.y),0.,1.));
}
