import * as T from "./vendor/three.module.min.js";
import { point, horizon, buildPass } from "./landscape.mjs";
import { road, clamp, mix } from "./race.mjs";
import { assets, vehicles } from "./models.mjs";

const sunDir = new T.Vector3(.76,.265,-.65).normalize();

function grade(target) {
  const shader = new T.ShaderMaterial({
    uniforms: { frame: { value: target.texture }, motion: {value:0}, pixel: {value: new T.Vector2()} },
    vertexShader: `varying vec2 u;
      void main(){ u=uv; gl_Position=vec4(position.xy,0.,1.); }`,
    fragmentShader: `varying vec2 u; uniform sampler2D frame; uniform float motion; uniform vec2 pixel;
      void main(){
        vec2 d=u-vec2(.5,.54);
        float edge=smoothstep(.12,.55,length(d*vec2(1.24,.85)));
        vec3 col=texture2D(frame,u).rgb;
        if(motion>.0001){
          vec2 v=motion*edge*d;
          for(int i=1;i<=6;i++) col+=texture2D(frame,u+v*(float(i)/6.-.5)).rgb;
          col/=7.;
        }else{
          vec3 mixIn=texture2D(frame,u+pixel*.38).rgb+texture2D(frame,u-pixel*.38).rgb;
          col=mix(col,.5*mixIn,.3);
        }
        col*=1.-.21*dot(d,d);
        col=col*vec3(1.025,1.,.972)+vec3(.0016,.0025,.0045);
        gl_FragColor=vec4(col,1.);
        #include <tonemapping_fragment>
        #include <colorspace_fragment>
      }`,
    depthTest:false, depthWrite:false
  });
  const post = new T.Scene();
  post.add(new T.Mesh(new T.PlaneGeometry(2,2),shader));
  return { post, shader, lens:new T.Camera() };
}

export async function createView(canvas) {
  const gl=new T.WebGLRenderer({canvas, powerPreference:"high-performance", alpha:false});
  gl.info.autoReset=false;
  gl.shadowMap.enabled=true;
  gl.shadowMap.type=T.PCFShadowMap;
  gl.toneMapping=T.ACESFilmicToneMapping;
  gl.toneMappingExposure=1.07;
  const scene=new T.Scene();
  scene.fog=new T.FogExp2(0xe3c49d,.0033);
  const camera=new T.PerspectiveCamera(56,1,.13,15500);
  const art=await assets(gl);
  const env=new T.PMREMGenerator(gl);
  const reflect=env.fromEquirectangular(art.maps.sky);
  env.dispose();
  scene.environment=reflect.texture;
  scene.environmentIntensity=1.02;
  scene.environmentRotation.y=-1.58;
  const backdrop=horizon(scene,art.maps,art.dem);
  const key=new T.DirectionalLight(0xffdbab,5.7);
  key.castShadow=true;
  key.shadow.mapSize.set(2048,2048);
  Object.assign(key.shadow.camera,{left:-32,right:32,top:21,bottom:-21,near:1,far:147});
  key.shadow.normalBias=.027;
  key.shadow.bias=-.00024;
  key.shadow.radius=2;
  scene.add(key,key.target,new T.HemisphereLight(0xdce9ff,0xccb496,1.37));
  const course=buildPass(scene,art.maps,art.scans);
  const fleet=vehicles(scene,art);
  const target = new T.WebGLRenderTarget(1,1,{type:T.HalfFloatType});
  const {post, shader, lens}=grade(target);
  let aspect=1, ratio=1;
  function resize(quality=1) {
    const width=canvas.clientWidth, height=canvas.clientHeight;
    if (!width || !height) return;
    aspect=width/height;
    ratio=Math.min(1.45, window.devicePixelRatio, Math.sqrt(2100000/(width*height))) * quality;
    const w=Math.round(width*ratio),h=Math.round(height*ratio);
    gl.setSize(w,h,false);
    target.setSize(w,h);
    shader.uniforms.pixel.value.set(1/w,1/h);
    camera.aspect=aspect;
    camera.updateProjectionMatrix();
  }
  resize();
  function place(obj,s,x,yaw=0,roll=0,pitch=0) {
    const r=road(s);
    obj.position.copy(point(s,x,.012));
    obj.rotation.set(-Math.atan(r.grade/r.scale),-r.yaw,0,"YXZ");
    obj.rotateY(-yaw);
    obj.rotateZ(roll);
    obj.rotateX(pitch);
    obj.position.y+=Math.abs(roll)*.5+Math.abs(pitch)*1.1;
  }
  function draw(g,view=0,braking=false) {
    gl.info.reset();
    course(g.s);
    const {player,others}=fleet;
    place(player.group,g.s,g.x,g.yaw,g.roll,g.pitch);
    player.stop.emissiveIntensity=braking||g.slide>.2?5.2:.96;
    player.rotation.value=-g.s/.395;
    player.turn.value=-.24*g.steer+.18*g.slideSide*g.slide;
    player.driver.rotation.z=g.roll*1.8;
    player.driver.rotation.y=Math.PI-.32*g.steer-.15*g.slideSide*g.slide;
    player.driver.rotation.x=g.pitch*2.7-.018;
    for(const o of others.values()) o.group.visible=false;
    for(const [i,car] of g.cars.entries()){
      const gap=car.s-g.s;
      if(gap < (view===2?-135:-19)||gap>255) continue;
      if(!others.has(i)) others.set(i,fleet.build(car,i));
      const model=others.get(i);
      model.group.visible=true;
      place(model.group,car.s,car.x,car.speed<0 || (car.hit && car.x<0) ? Math.PI:0,0,car.hit?-.052:0);
    }
    const pace=clamp((g.speed-17)/24,0,1);
    const impact=clamp(g.crashTime,0,1);
    const width=clamp((1.35-aspect)/.9,0,1);
    const dist=(view===1?9.3:6.75)+width*2.05+pace*.45+impact*1.45;
    const rise=(view===1?3.42:2.05)+width*.75+impact*1.25;
    const jitter=(.007+pace*.015+Math.min(g.slip,.8)*.04)*sinWave(g.time);
    const lean = clamp(g.lateral*.16,-.74,.74);
    const near=point(g.s,g.x);
    const base=road(g.s);
    const horizontal=new T.Vector3(Math.sin(base.yaw),0,-Math.cos(base.yaw));
    const right=new T.Vector3(Math.cos(base.yaw),0,Math.sin(base.yaw));
    let look;
    if(view===2) {
      camera.position.copy(near).addScaledVector(horizontal,6.78+width*2).addScaledVector(right,-.93);
      camera.position.y+=1.51;
      look=point(g.s,g.x,1);
    } else {
      camera.position.copy(near).addScaledVector(horizontal,-dist).addScaledVector(right,-lean);
      camera.position.y+=rise+dist*base.grade/base.scale+jitter;
      look=point(g.s+12,g.x+.44*lean,view===1?.03:.36);
    }
    camera.fov=(view===2?43:53)+pace*10+width*11;
    camera.updateProjectionMatrix();
    camera.lookAt(look);
    camera.rotateZ(-g.roll*.31);
    backdrop.position.copy(camera.position);
    key.target.position.copy(point(g.s+13));
    key.position.copy(key.target.position).addScaledVector(sunDir,75);
    shader.uniforms.motion.value= Math.max(0,pace-.21)*.048;
    gl.setRenderTarget(target);
    gl.render(scene,camera);
    gl.setRenderTarget(null);
    gl.render(post,lens);
    return { calls:gl.info.render.calls, triangles:gl.info.render.triangles, ratio };
  }
  function dispose() {
    const resources=new Set([reflect,target,key.shadow,...Object.values(art.maps),
      ...Object.values(art.scans).flatMap(pair=>[pair.near,pair.far])]);
    for(const root of [scene,post]) root.traverse(o=>{
      if(o.geometry) resources.add(o.geometry);
      if(o.isInstancedMesh) resources.add(o);
      if(o.material) {
        resources.add(o.material);
        if(o.material.map) resources.add(o.material.map);
      }
    });
    for(const o of resources) o.dispose();
    gl.dispose();
  }
  return {draw,resize,dispose};
}

function sinWave(t) {
  return mix(Math.sin(39*t),Math.sin(85*t),.35);
}
