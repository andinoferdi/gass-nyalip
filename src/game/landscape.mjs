import * as T from "./vendor/three.module.min.js";
import { road, clamp, mix, finish } from "./race.mjs";
import { decal } from "./models.mjs";

const { sin, cos, abs, PI } = Math;
const up = new T.Vector3(0,1,0);
function random(seed) {
  return () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 4294967296;
  };
}

export function point(s, x = 0, height = 0) {
  const r = road(s);
  return new T.Vector3(r.x + x * cos(r.yaw), r.y + height, -s + x * sin(r.yaw));
}

// A row traverses the pass from left to right. Successive rows run downhill.
function grid(cols, rows, at) {
  const positions = [], uv = [], indices = [], colors = [];
  for (let row = 0; row <= rows; row++) {
    for (let col = 0; col <= cols; col++) {
      const [p, u, v, tint] = at(col, row);
      positions.push(p.x, p.y, p.z);
      uv.push(u, v);
      if (tint) colors.push(tint.r, tint.g, tint.b);
      if (row && col) {
        const i = row * (cols+1) + col, j = i - cols - 1;
        indices.push(j-1, j, i-1, i-1, j, i);
      }
    }
  }
  const g = new T.BufferGeometry();
  g.setAttribute("position", new T.Float32BufferAttribute(positions, 3));
  g.setAttribute("uv", new T.Float32BufferAttribute(uv, 2));
  if (colors.length) g.setAttribute("color", new T.Float32BufferAttribute(colors, 3));
  g.setIndex(indices);
  g.computeVertexNormals();
  return g;
}

function material(maps, key, color, normal) {
  return new T.MeshStandardMaterial({
    color, map: maps[key], normalMap: maps[key + "N"],
    normalScale: new T.Vector2(normal,normal), roughness: .92, side: T.DoubleSide
  });
}

function asphalt(maps) {
  const mat = material(maps, "asphalt_01", 0x99999e, .74);
  mat.roughness = .83;
  mat.onBeforeCompile = shader => {
    shader.fragmentShader = shader.fragmentShader.replace("#include <map_fragment>", `
      #include <map_fragment>
      vec2 street = vMapUv * 3.75;
      float x = abs(street.x);
      vec3 grit = texture2D(map, vMapUv * .26 + 7.1).rgb;
      float gravel = texture2D(map, vMapUv * 2.14).g;
      float variation = smoothstep(.08,.39,grit.r);
      float edges = smoothstep(3.7,4.6,x + (variation-.5)*.44);
      float tracks = smoothstep(.22,.62,abs(abs(x-2.05)-.83));
      diffuseColor.rgb *= (.72 + .32*tracks) * (.82 + .36*variation);
      float ripple=texture2D(map,vMapUv*vec2(.52,.048)).r;
      float fissure=abs(street.x-(2.84+.37*sin(street.y*.09)+.2*sin(street.y*.22)+.17*(ripple-.24)));
      float crack=(1.-smoothstep(.005,.032+fwidth(street.x),fissure))*smoothstep(.15,.29,grit.g);
      diffuseColor.rgb *= (.9+.43*ripple)*(1.-.73*crack);
      diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.24,.182,.125)*grit*3.,edges*.76);
      float grain = sampledDiffuseColor.r*.6+gravel*.4;
      float dist = min(abs(x-.122)-.058,abs(x-3.97)-.071);
      float width = max(.003, fwidth(street.x)*.6);
      float stripe = 1.-smoothstep(-width,width,dist+(grit.r-.23)*.06);
      vec3 paint = x < 1. ? vec3(.85,.43,.064) : vec3(.80,.77,.665);
      float wear = smoothstep(.09,.31,grain*1.22);
      diffuseColor.rgb = mix(diffuseColor.rgb,paint*(.38+.88*grain),stripe*wear*.8);
      if(abs(street.y-2400.)<.7 && x<4.04) {
        float checker=mod(floor(street.x/.34)+floor(street.y/.34),2.);
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.018+.73*checker),.8*wear);
      }
    `);
  };
  return mat;
}

function shoulder(s, x) {
  const distance = Math.max(0, abs(x) - 4.55);
  const rough = .14 * sin(3*x + .75*s) + .09 * cos(4*s-x) + .23 * sin(.51*s-.78*x);
  const gate = clamp(distance / 3, 0, 1);
  const shelf = distance * (.035 + .07*sin(s/13)) + rough*gate;
  if (x > 0) return shelf - Math.max(0,distance - 4 - 3*sin(s*.04)) * (.33+.19*cos(s/26));
  const crest = 4+2*sin(s/33)+1.6*cos(s/15);
  const rise = Math.max(0, distance-2.7);
  return shelf + Math.min(crest*1.42,rise) * (.92 + .25*sin(s/15) + .17*cos(s*.21+x*.32))
    - Math.max(0,rise-28)*.46;
}

const widths = [4.54,5.2,6,7,8,9.5,11,13,16,20,24,29,37,48,65,86];

// Interpolate the same triangle drawn by grid(), including the reversed left bank.
function ground(s, x) {
  const side=Math.sign(x);
  const column=widths.findIndex(w=>w>=abs(x));
  const a=side*widths[side>0?column-1:column];
  const b=side*widths[side>0?column:column-1];
  const u=(x-a)/(b-a);
  const row=Math.floor(s*.75);
  const t=row*4/3, next=(row+1)*4/3;
  const v=s*.75-row;
  const corners=u+v<1?
    [[t,a,1-u-v],[t,b,u],[next,a,v]]:
    [[next,b,u+v-1],[t,b,1-v],[next,a,1-u]];
  const p=new T.Vector3();
  for(const [z,w,weight] of corners) p.addScaledVector(point(z,w,shoulder(z,w)-.025),weight);
  return p;
}

// A 2 × 2 set of Santa Lucia Range elevation tiles. Keep the slopes in
// world coordinates so the roadside moves against the more distant ridges.
function highlands(scene, maps, dem) {
  const sample=(u,v)=>dem[clamp(Math.floor(v),0,511)*512+clamp(Math.floor(u),0,511)]/8;
  function ridge(back) {
    const count=back?128:256, stride=512/count;
    const geo=grid(count,count,(i,j)=>{
      const u=i*stride,v=511-j*stride;
      const x=(u-(back?236:295))*(back?40:16);
      const z=back?-5100-16*(511-v):(v-343)*16;
      const distance=Math.abs(x-road(clamp(-z,0,finish)).x);
      const clearance=clamp(Math.max(distance-100,-z-finish-220,z-140)/480,0,1);
      const h=sample(back?511-u:u,v);
      const smooth=clearance*clearance*(3-2*clearance);
      const y=back?h*1.96-265:mix(-.074*clamp(-z,0,finish)-74,h-322,smooth);
      const shade=(sample(u+3,v)+sample(u-3,v)+sample(u,v-3)+sample(u,v+3))*.25-h;
      const color=new T.Color(0xffebc6).multiplyScalar(clamp(1-shade*.016,.59,1.21));
      return [new T.Vector3(x,y,z),x/144,z/144,color];
    });
    const mountain=new T.MeshStandardMaterial({
      map:maps.withered_grass,roughness:1,vertexColors:true,fog:false
    });
    mountain.onBeforeCompile=shader=>{
      shader.uniforms.cliff={value:maps.rock_face_03};
      shader.fragmentShader="uniform sampler2D cliff;\n"+shader.fragmentShader
        .replace("#include <map_fragment>",`
          #include <map_fragment>
          vec3 weather=texture2D(cliff,vMapUv*.36).rgb;
          float steep=1.-abs(inverseTransformDirection(normalize(vNormal),viewMatrix).y);
          float scatter=texture2D(map,vMapUv*3.64).g;
          float thicket=smoothstep(.21,.42,weather.r*.65+scatter*.4+steep*.19);
          diffuseColor.rgb=mix(diffuseColor.rgb*vec3(1.48,1.28,1.05),weather*vec3(.82,.74,.63),smoothstep(.082,.35,steep));
          diffuseColor.rgb*=mix(vec3(1.),vec3(.22,.30,.18),thicket);
        `).replace("#include <opaque_fragment>",`
          float miles=length(vViewPosition)*.001;
          float optical=1.-exp(-.175*miles);
          float sunward=max(0.,dot(normalize(-vViewPosition),mat3(viewMatrix)*normalize(vec3(.76,.265,-.65))));
          vec3 haze=mix(vec3(.454,.537,.74),vec3(1.32,.967,.666),pow(sunward,7.));
          outgoingLight=mix(outgoingLight,haze,optical);
          #include <opaque_fragment>
        `);
    };
    scene.add(new T.Mesh(geo,mountain));
  }
  ridge(false);
  ridge(true);
}

export function horizon(scene, maps, dem) {
  highlands(scene,maps,dem);
  const sky = new T.Mesh(new T.SphereGeometry(14100, 84, 42), new T.ShaderMaterial({
    side:T.BackSide, depthWrite:false,
    uniforms:{photo:{value:maps.sky}},
    vertexShader:`varying vec3 ray;
      void main(){ray=position;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
    fragmentShader:`uniform sampler2D photo; varying vec3 ray;
    void main(){
      vec3 d=normalize(ray);
      float elev=asin(d.y);
      float theta=atan(d.x,-d.z);
      float dist=length(d-normalize(vec3(.76,.265,-.65)));
      vec2 uv=vec2(.599+(theta-.86)/6.283185,.54+max(0.,elev)/1.56);
      vec3 base=texture2D(photo,uv).rgb;
      float cloud=smoothstep(.37,.93,base.r);
      vec3 blue=mix(vec3(.23,.48,.86),vec3(.036,.285,.72),smoothstep(.05,.42,elev));
      vec3 sky=mix(blue*mix(.96,1.23,base.b),base*vec3(1.43,1.25,1.1),cloud);
      sky=mix(vec3(.705,.719,.795),sky,smoothstep(-.018,.25,elev));
      sky+=vec3(1.,.732,.42)*(.082/(dist+.04)+4.5*exp(-dist*34.));
      sky+=vec3(15.,12.,7.)*(1.-smoothstep(.011,.014,dist));
      gl_FragColor=vec4(sky,1.);
    }`
  }));
  sky.renderOrder=-10;
  scene.add(sky);
  return sky;
}

function naturalMaterials(maps) {
  const result={};
  for(const key of ["outcrop","escarpment","rubble","slab"]){
    const mat=material(maps,key,0xfff0d9,.97);
    mat.normalScale.y*=-1;
    mat.roughness=.91;
    result[key]=mat;
  }
  for(const key of ["scrub","didelta","rooibos","oats"]){
    const mat=new T.MeshLambertMaterial({
      map:maps[key],side:T.DoubleSide,alphaTest:key==="didelta"?0:.31,
      color:key==="oats"?0xffecb6:0xebe0b4
    });
    mat.onBeforeCompile=shader=>{
      shader.fragmentShader=shader.fragmentShader.replace("#include <opaque_fragment>",`
        outgoingLight+=diffuseColor.rgb*vec3(.42,.36,.21);
        #include <opaque_fragment>
      `);
    };
    result[key]=mat;
  }
  return result;
}

function instanceBatch(parent, shape, mat, objects, shadow) {
  if (!objects.length) return;
  const batch = new T.InstancedMesh(shape, mat, objects.length);
  for (const [i, obj] of objects.entries()) {
    obj.updateMatrix();
    batch.setMatrixAt(i, obj.matrix);
    if (obj.userData.color) batch.setColorAt(i, obj.userData.color);
  }
  batch.castShadow=shadow;
  batch.receiveShadow=true;
  parent.add(batch);
}

function put(list, pos, size, rotation, tint) {
  const object = new T.Object3D();
  object.position.copy(pos);
  object.scale.set(...size);
  object.rotation.set(...rotation);
  if(tint) object.userData.color=tint;
  list.push(object);
}

export function buildPass(scene, maps, scans) {
  const tarmac=asphalt(maps), stone=material(maps,"rock_face_03",0xb69e88,1.15);
  const dirt=material(maps,"dry_ground_rocks",0xcbad88,.9);
  const face=material(maps,"cliff_side",0xba9983,1.2);
  const scrub=material(maps,"withered_grass",0xc5ac7e,.8);
  const poleMat=new T.MeshStandardMaterial({color:0x513f2f});
  const steel=new T.MeshStandardMaterial({color:0x989089,metalness:.58,roughness:.45});
  const dark=new T.MeshStandardMaterial({color:0x221f1a});
  const white=new T.MeshStandardMaterial({color:0xe1d6c4});
  const mirror=new T.MeshStandardMaterial({color:0xffb13e,emissive:0x6d2102});
  const natural=naturalMaterials(maps);
  const box=new T.BoxGeometry(), post=new T.CylinderGeometry(.72,1,1,9);
  const chunks=[];
  function chunk(start) {
    const rng=random(470053+start);
    const group=new T.Group();
    const add=(geom,mat,cast=false)=>{
      const mesh=new T.Mesh(geom,mat);
      mesh.castShadow=cast; mesh.receiveShadow=true;
      group.add(mesh);
    };
    add(grid(2,64,(i,j)=>[point(start+j,(i-1)*4.56), (i-1)*4.56/3.75, (start+j)/3.75]),tarmac);
    for(const side of [-1,1]) {
      for(const [from,to,mat] of [[0,3,dirt],[3,5,scrub],[5,15,side<0?face:stone]]) {
        add(grid(to-from,48,(i,j)=>{
          const s=start+j*64/48;
          const x=side*widths[side>0?i+from:to-i], y=shoulder(s,x);
          const p=point(s,side*Math.min(abs(x),20),y-.025);
          p.x+=side*Math.max(0,abs(x)-20);
          const size=from===5?11:4.8;
          return [p,(x+y*side*.44)/size,s/size];
        }),mat);
      }
    }
    const poles=[], rails=[], caps=[], insulators=[], reflectors=[];
    const props=Object.fromEntries(Object.keys(scans).map(key=>[key,[]]));
    // The front of each cliff scan faces local +Z. Turn it towards the
    // painted edge, then sink the survey boundary into the bank.
    for(let slot=0;slot<4;slot++) {
      const s=start+slot*16+8;
      const tall=sin(s*.032+.58)>.07;
      const key=tall?"escarpment":"outcrop";
      const width=tall?18+rng()*5:10+rng()*5.6;
      const depth=tall?.163:.265;
      const x=-(5.78+width*depth+rng()*1.78);
      const p=point(s,x,-1.22-.63*rng());
      put(props[key],p,[width,width*(.83+.27*rng()),width],
        [0,PI*.5-road(s).yaw+.085*(rng()-.5),.035*(rng()-.5)],
        new T.Color().setScalar(.9+rng()*.32));
    }
    for(let i=0;i<62;i++) {
      const s=start+rng()*64, side=rng()<.53?-1:1;
      const w=i<13?.74+rng()*1.7:.07+Math.pow(rng(),3)*.62;
      const x=side*(4.71+w*.74+rng()*(i<13?5.7:2.6));
      const pos=ground(s,x);
      pos.y-=w*.144;
      put(props[i%3===0?"rubble":"slab"],pos,[w,w,w],
        [rng()*.25,rng()*6.28,.13*(rng()-.5)],new T.Color().setScalar(.66+.42*rng()));
    }
    for(let i=0;i<410;i++) {
      const name=i<4?"didelta":i<24?"scrub":i<92?"rooibos":"oats";
      const grass=name==="oats";
      const s=start+rng()*64,side=rng()<.57?1:-1;
      const clusters=.5+.5*sin(s*.58+side);
      const gap=(grass?.16:1)+Math.pow(rng(),1.56)*(grass?4.9:11);
      const x=side*(4.55+gap);
      const h=grass?.13+rng()*.49:i<24?.73+1.43*rng():.37+rng()*.81;
      const w=h*(grass?1.48:1.26);
      const pos=ground(s,x);
      pos.y-=h*(name==="scrub"?.21:.054);
      const tint=new T.Color().setRGB(1,.81+.19*rng(),.65+.21*rng())
        .multiplyScalar((.83+.32*rng())*(grass?1.76:1));
      put(props[name],pos,[w,h*(.73+.34*clusters),w],[.05*(rng()-.5),rng()*2*PI,.17*(rng()-.5)],tint);
    }
    for(const [name,objects] of Object.entries(props)) {
      if(!objects.length) continue;
      instanceBatch(group,scans[name].near,natural[name],objects,false);
      group.children.at(-1).userData.asset=name;
    }
    const wire=[];
    for (const s of [start+14,start+46]) {
      const x=6.35, y=shoulder(s,x);
      const yaw=-road(s).yaw;
      put(poles,point(s,x,y+4.32),[.15,9.4,.15],[0,0,0]);
      put(rails,point(s,x,y+8.23),[3.18,.16,.15],[0,yaw,0]);
      for(const off of [-1.29,0,1.29]) {
        const top=off===0?9.2:8.54;
        put(insulators,point(s,x+off,y+top-.09),[.11,.28,.11],[0,0,0]);
        const a=point(s,x+off,y+top), b=point(s+32,x+off,shoulder(s+32,x)+top);
        const pos=t=>a.clone().lerp(b,t).addScaledVector(up,-4*t*(1-t)*(.82+off*.1));
        for(let k=0;k<14;k++) wire.push(...pos(k/14).toArray(),...pos((k+1)/14).toArray());
      }
    }
    const cables = new T.BufferGeometry();
    cables.setAttribute("position",new T.Float32BufferAttribute(wire,3));
    group.add(new T.LineSegments(cables,new T.LineBasicMaterial({color:0x261f19,transparent:true,opacity:.82})));
    for(let s=start+6;s<start+64;s+=16) {
      for (const x of [-4.94,4.94]) {
        put(caps,point(s,x,.39),[.105,.94,.115],[0,-road(s).yaw,0]);
        put(insulators,point(s,x,.72),[.116,.245,.125],[0,-road(s).yaw,0]);
        put(reflectors,point(s,x,.735),[.075,.097,.132],[0,-road(s).yaw,0]);
      }
    }
    instanceBatch(group,post,poleMat,poles,true);
    instanceBatch(group,box,poleMat,rails,true);
    instanceBatch(group,box,dark,insulators,true);
    instanceBatch(group,box,white,caps,true);
    instanceBatch(group,box,mirror,reflectors,false);
    if(start<finish && start+64>=finish) {
      const banner=decal(768,96,c=>{
        c.fillStyle="#241f1c"; c.fillRect(0,0,768,96);
        c.fillStyle="#ffcf80"; c.font="italic 900 70px Arial"; c.textAlign="center";
        c.fillText("F I N I S H",384,74);
        for(const x of [0,648]) for(let i=0;i<5;i++)for(let j=0;j<4;j++)
          if((i+j)%2) c.fillRect(x+i*24,j*24,24,24);
      });
      const sign=new T.Mesh(new T.PlaneGeometry(9.85,1.2),new T.MeshBasicMaterial({map:banner,side:T.DoubleSide}));
      sign.position.copy(point(finish,0,5.1));
      sign.rotation.y=-road(finish).yaw;
      sign.castShadow=true;
      group.add(sign);
      const supports=[];
      for(const x of [-4.92,4.92]) put(supports,point(finish,x,2.7),[.155,6,.155],[0,0,0]);
      instanceBatch(group,box,steel,supports,true);
    }
    if (sin((start+50)/155)>.32) {
      const guard=[];
      for(let s=start;s<start+64;s+=4) {
        const a=point(s,5.28,.67), b=point(s+4,5.28,.67);
        const dist=a.distanceTo(b);
        put(guard,point(s,5.28,.32),[.12,.77,.12],[0,0,0]);
        for(const dh of [0,.15]) {
          const beam=new T.Object3D();
          beam.position.copy(a).lerp(b,.5);
          beam.position.y+=dh;
          beam.scale.set(.085,.15,dist+.05);
          beam.quaternion.setFromUnitVectors(new T.Vector3(0,0,1),b.clone().sub(a).normalize());
          guard.push(beam);
        }
      }
      instanceBatch(group,box,steel,guard,true);
    }
    group.visible=false;
    scene.add(group);
    return group;
  }
  for(let s=-64;s<finish+320;s+=64) chunks.push({s,group:null});
  return s=>{
    for(const entry of chunks) {
      const distance=entry.s-s;
      const active=distance>=-89 && distance<272;
      if(active && !entry.group) entry.group=chunk(entry.s);
      if(entry.group) entry.group.visible=active;
      if(active) for (const mesh of entry.group.children) {
        const name=mesh.userData.asset;
        if(!name) continue;
        const cliff=name==="outcrop"||name==="escarpment";
        const near=distance<(cliff?75:18)&&distance>-75;
        mesh.geometry=near?scans[name].near:scans[name].far;
        mesh.visible=distance<(cliff?272:name==="oats"?87:180);
        mesh.castShadow=distance<52&&name!=="oats"&&name!=="rubble";
      }
    }
  };
}
