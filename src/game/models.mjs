import * as T from "./vendor/three.module.min.js";

async function loadModel(id) {
  const file = await fetch("/pass/" + id + ".mesh");
  if (!file.ok) throw new Error("Missing model " + id);
  const data = await file.arrayBuffer();
  const bytes = new DataView(data);
  let offset = bytes.getUint32(0, true) + 4;
  const parts = JSON.parse(new TextDecoder().decode(new Uint8Array(data, 4, offset - 4)));
  return parts.map(([name, count, length]) => {
    const geometry = new T.BufferGeometry();
    const positions = new Float32Array(count * 3);
    const normals = new Int16Array(count * 3);
    const uv = new Float32Array(count * 2);
    for (let i = 0; i < count; i++, offset += 24) {
      for (let j = 0; j < 3; j++) {
        positions[i * 3 + j] = bytes.getFloat32(offset + j * 4, true);
        normals[i * 3 + j] = bytes.getInt16(offset + 12 + j * 2, true);
      }
      uv[i * 2] = bytes.getInt16(offset + 18, true) / 8000;
      uv[i * 2 + 1] = bytes.getInt16(offset + 20, true) / 8000;
    }
    const index = new Uint32Array(data, offset, length);
    if (["rubber","rim","rear","metal","black"].includes(name)) {
      // The original configurator asset displays its front wheels turned 30 degrees.
      // Select connected wheel parts so fenders sharing a material stay in place.
      const parent = Uint32Array.from({length:count}, (_,i)=>i);
      const find = i=>{
        while (i!==parent[i]) { parent[i]=parent[parent[i]]; i=parent[i]; }
        return i;
      };
      for(let i=0;i<length;i+=3) {
        const a=find(index[i]);
        parent[find(index[i+1])]=a;
        parent[find(index[i+2])]=a;
      }
      const ignore=new Set();
      for(let i=0;i<count;i++) {
        const x=positions[i*3], y=positions[i*3+1], z=positions[i*3+2];
        if(Math.abs(x)<.61||Math.abs(y-.555)>.407||Math.abs(z+1.275)>.46) ignore.add(find(i));
      }
      for(let i=0;i<count;i++) {
        if(ignore.has(find(i))) continue;
        const a=i*3, center=positions[a]<0?-1.01:.982;
        const x=positions[a]-center,z=positions[a+2]+1.275;
        positions[a]=center+x*.866025+z*.5;
        positions[a+2]=-1.275+z*.866025-x*.5;
        const nx=normals[a], nz=normals[a+2];
        normals[a]=nx*.866025+nz*.5;
        normals[a+2]=nz*.866025-nx*.5;
      }
    }
    geometry.setAttribute("position", new T.BufferAttribute(positions, 3));
    geometry.setAttribute("normal", new T.BufferAttribute(normals, 3, true));
    geometry.setAttribute("uv", new T.BufferAttribute(uv, 2));
    geometry.setIndex(new T.BufferAttribute(index, 1));
    offset += length * 4;
    return { name, geometry };
  });
}

export async function assets(renderer) {
  const loader = new T.TextureLoader();
  const maps = {};
  const texture = async (id, file, color = false) => {
    const tex = await loader.loadAsync("/pass/" + file);
    tex.colorSpace = color ? T.SRGBColorSpace : T.NoColorSpace;
    tex.anisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy());
    tex.wrapS = tex.wrapT = T.RepeatWrapping;
    maps[id] = tex;
  };
  const surfaces = ["asphalt_01", "dry_ground_rocks", "rock_face_03", "cliff_side", "withered_grass"];
  const scans={};
  const pack = async (name,rock) => {
    const [near,far] = await Promise.all([
      loadModel(name), loadModel(name+"-lo"),texture(name,name+".webp",true),
      rock && texture(name+"N",name+"-n.webp")
    ]);
    maps[name].flipY=false;
    if(rock) maps[name+"N"].flipY=false;
    scans[name]={near:near[0].geometry,far:far[0].geometry};
  };
  const [coupe, traffic, head, dem] = await Promise.all([
    loadModel("coupe"), loadModel("coupe-lo"), loadModel("driver"),
    fetch("/pass/santa-lucia.dem").then(async response=>{
      const data=await response.arrayBuffer();
      if(!response.ok || data.byteLength!==512*512*2) throw Error("Invalid elevation grid");
      return new Int16Array(data);
    }),
    ...["outcrop","escarpment","slab","rubble"].map(n=>pack(n,true)),
    ...["didelta","oats","scrub","rooibos"].map(n=>pack(n,false)),
    texture("skin","skin-n.webp"),
    texture("sky", "sunset.jpg", true), texture("face", "face.webp", true),
    texture("ao", "occlusion.webp"),
    ...surfaces.flatMap(id => [
      texture(id, id + "_diff.webp", true),
      texture(id + "N", id + "_nor_gl.webp")
    ])
  ]);
  maps.sky.mapping = T.EquirectangularReflectionMapping;
  maps.skin.flipY = maps.face.flipY = maps.ao.flipY = false;
  return { maps, coupe, traffic, head, dem, scans };
}

export function decal(w, h, draw) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  draw(c.getContext("2d"));
  const tex = new T.CanvasTexture(c);
  tex.colorSpace = T.SRGBColorSpace;
  return tex;
}

function bodywork(mat) {
  mat.onBeforeCompile = shader => {
    shader.vertexShader = "varying vec3 local;\n"+shader.vertexShader.replace("#include <begin_vertex>",
      "#include <begin_vertex>\nlocal=position;");
    shader.fragmentShader = "varying vec3 local;\n"+shader.fragmentShader.replace("#include <opaque_fragment>",`
      float x=abs(local.x);
      float y=local.y;
      if(local.z>1.99) {
        float line=y-.79-.066*x*x;
        float inset=max(abs(line)-.086,x-.974+abs(line)*.38);
        float louver=step(.57,fract(line*55.));
        if(inset<.006) outgoingLight*=.12;
        if(inset<0.) outgoingLight=vec3(.007,.006,.008)+vec3(.018,.013,.011)*louver;
        if(abs(line-.059)<.007 && x<.904) outgoingLight=vec3(.92,.013,.002);
        if(abs(line+.044)<.009 && x>.69 && x<.91) outgoingLight=vec3(1.42,.02,.007);
        if(y<.65+.031*x && x>.44 && x<.92) outgoingLight*=.23;
        if(abs(y-.975-.05*x*x)<.005 && x<.86) outgoingLight*=.34;
      }
      if(local.z < -1.92){
        if(y<.585-.13*x && x<.78 && y>.29) outgoingLight=vec3(.012,.011,.013);
        if(abs(y-.46)<.07 && x>.82 && x<1.) outgoingLight*=.09;
      }
      #include <opaque_fragment>
    `);
  };
}

function tireMotion(mat, rotation, turn) {
  mat.onBeforeCompile=shader=>{
    shader.uniforms.spin=rotation;
    shader.uniforms.turn=turn;
    shader.vertexShader=`
      uniform float spin, turn;
      mat3 wheel(vec3 p){
        float r=p.z<0.?turn:0.;
        float c=cos(r), s=sin(r), a=cos(spin), b=sin(spin);
        return mat3(c,0.,-s, 0.,1.,0., s,0.,c) * mat3(1.,0.,0., 0.,a,b, 0.,-b,a);
      }
    `+shader.vertexShader.replace("#include <beginnormal_vertex>",`
      #include <beginnormal_vertex>
      objectNormal=wheel(position)*objectNormal;
    `).replace("#include <begin_vertex>",`
      vec3 hub=vec3(sign(position.x)-.013,.555,position.z<0.?-1.275:1.585);
      vec3 transformed=hub+wheel(position)*(position-hub);
    `);
  };
}

export function vehicles(scene, art) {
  const shadow = decal(128, 256, c => {
    c.filter = "blur(7px)";
    c.fillStyle = "#060306ef";
    c.fillRect(15, 24, 98, 213);
    c.fillRect(11, 47, 106, 27);
    c.fillRect(9, 186, 110, 23);
  });
  const plate = decal(512, 144, c => {
    c.fillStyle = "#131416";
    c.fillRect(0, 0, 512, 144);
    c.strokeStyle = "#cfcabd";
    c.lineWidth = 5;
    c.strokeRect(7, 7, 498, 130);
    c.font = "bold 85px Arial";
    c.textAlign = "center";
    c.fillStyle = "white";
    c.fillText("B  1945  GN", 256, 104);
  });
  const contact = new T.MeshBasicMaterial({ map: shadow, transparent: true, depthWrite: false });
  const shade = new T.PlaneGeometry(2.75, 5.2);
  const shared = {
    glass: [0x19242c, .45, .12], black: [0x191819, .18, .55],
    metal: [0x797875, .84, .23], plate: [0x161513, .2, .32],
    trim: [0x211f21, .6, .28], signal: [0xff8c28, .6, .25],
    lamps: [0xffefce, .65, .18], rim: [0xaaa29a, .88, .21],
    rubber: [0x19171a, .02, .79], rear: [0xd0110a, .41, .18]
  };
  function build(car, i) {
    const player = !car;
    const group = new T.Group();
    const body = new T.Group();
    const paint = player ? 0xd23212 : car.rival ? 0xffb52f :
      [0xb7bfc0, 0x335062, 0x903027, 0x454648, 0xece2cf, 0x233632][i % 6];
    let stop, driver;
    const rotation={value:0}, turn={value:0};
    const parts = player ? art.coupe : art.traffic;
    for (const { name, geometry } of parts) {
      const [color, metalness, roughness] = name === "paint" ? [paint, .68, .19] : shared[name];
      const mat = new T.MeshStandardMaterial({ color, metalness, roughness,
        envMapIntensity: 1.35, side: T.DoubleSide });
      if(name==="paint") bodywork(mat);
      if(player && (name==="rubber"||name==="rim")) tireMotion(mat,rotation,turn);
      if (player && !["lamps","signal","glass","rear"].includes(name)) {
        mat.aoMap = art.maps.ao;
        mat.aoMapIntensity = .8;
      }
      if (name === "glass") {
        mat.transparent = true;
        mat.opacity = .41;
        mat.depthWrite = false;
        mat.side = T.FrontSide;
      }
      if (name === "rear") {
        mat.emissive.setHex(0xff0801);
        mat.emissiveIntensity = 1.2;
        stop = mat;
      }
      if (name === "lamps") {
        mat.emissive.setHex(0xffebbb);
        mat.emissiveIntensity = 2;
      }
      const mesh = new T.Mesh(geometry, mat);
      mesh.castShadow = name !== "glass";
      mesh.receiveShadow = true;
      body.add(mesh);
    }
    if (player) {
      const skin=new T.MeshStandardMaterial({map:art.maps.face,normalMap:art.maps.skin,
        normalScale:new T.Vector2(.74,-.74),color:0xffe2d0,roughness:.57});
      skin.onBeforeCompile=shader=>{
        shader.vertexShader="varying vec3 head;\n"+shader.vertexShader.replace("#include <begin_vertex>",
          "#include <begin_vertex>\nhead=position;");
        shader.fragmentShader="varying vec3 head;\n"+shader.fragmentShader.replace("#include <opaque_fragment>",`
          if(head.y<-.069+.14*abs(head.x)) outgoingLight*=vec3(.053,.077,.104);
          float hairline=.066+.79*head.z-.23*abs(head.x);
          float fuzz=fract(sin(dot(floor(head*690.),vec3(.3,7.1,4.3)))*650.);
          float roots=smoothstep(hairline-.008,hairline+.003,head.y+fuzz*.006);
          outgoingLight*=mix(vec3(1.),vec3(.062,.051,.042)*(.8+fuzz),roots);
          #include <opaque_fragment>
        `);
      };
      driver = new T.Mesh(art.head[0].geometry, skin);
      driver.position.set(0, 1.096, -.23);
      driver.scale.set(1.29,1.014,1.04);
      driver.rotation.y = Math.PI;
      body.add(driver);
      // The portrait scan has closed lids. The lenses sit just clear of the brow.
      const frame = new T.MeshStandardMaterial({color:0x49382b,metalness:.76,roughness:.27});
      const lens = new T.MeshStandardMaterial({color:0x0d1820,metalness:.62,roughness:.11,envMapIntensity:1.7});
      const bridge = new T.Mesh(new T.BoxGeometry(.032,.004,.004),frame);
      bridge.position.set(0,.077,.095);
      driver.add(bridge);
      for(const side of [-1,1]){
        for(const [surface,z,r] of [[frame,.088,1.08],[lens,.09,1]]){
          const glass=new T.Mesh(new T.SphereGeometry(1,18,12),surface);
          glass.position.set(side*.033,.071,z);
          glass.scale.set(.029*r,.021*r,.006);
          glass.rotation.y=side*.31;
          driver.add(glass);
        }
        const temple=new T.Mesh(new T.BoxGeometry(.004,.005,.088),frame);
        temple.position.set(side*.065,.079,.038);
        temple.rotation.y=-side*.14;
        driver.add(temple);
      }
      const jacket = new T.Mesh(new T.SphereGeometry(1, 20, 14), new T.MeshStandardMaterial({color: 0x454d59}));
      jacket.scale.set(.313,.262,.19);
      jacket.position.set(0,.802,-.169);
      body.add(jacket);
      const suit = new T.MeshStandardMaterial({color:0x354257,roughness:.9});
      const strap = new T.MeshStandardMaterial({color:0xb1451b,roughness:.9});
      for (const side of [-1,1]) {
        const harness=new T.Mesh(new T.BoxGeometry(.067,.34,.018),strap);
        harness.position.set(.126*side,.906,-.32);
        harness.rotation.z=-side*.29;
        harness.rotation.x=.35;
        body.add(harness);
        const arm=new T.Mesh(new T.CapsuleGeometry(.07,.36,5,12),suit);
        arm.position.set(side*.234,.89,-.37);
        arm.rotation.set(-1.35,side*.14,0);
        body.add(arm);
        const hand = new T.Mesh(new T.SphereGeometry(.062,12,8),suit);
        hand.position.set(side*.19,.909,-.64);
        body.add(hand);
      }
      const emblem = decal(512,84,c=>{
        c.font="italic 900 67px Arial";
        c.textAlign="center";
        c.fillStyle="#dedbd5";
        c.fillText("N Y A L I P",256,66);
      });
      const logo = new T.Mesh(new T.PlaneGeometry(.386,.063),new T.MeshBasicMaterial({map:emblem,transparent:true}));
      logo.position.set(0,.785,2.229);
      body.add(logo);
      const chrome = new T.MeshStandardMaterial({color:0x969288, metalness:.92, roughness:.24});
      const pipe=new T.TorusGeometry(.056,.01,8,22);
      for(const x of [-.82,-.663,.663,.82]) {
        const tip=new T.Mesh(pipe,chrome);
        tip.position.set(x,.405,2.218-.12*x*x);
        tip.scale.x=1.26;
        body.add(tip);
      }
      const tag = new T.Mesh(new T.PlaneGeometry(.405, .115), new T.MeshStandardMaterial({ map: plate }));
      tag.position.set(0, .485, 2.206);
      body.add(tag);
    }
    body.scale.set(.81, player ? 1 : 1.04 + (i % 3) * .1, 1);
    body.position.y = -.157 * body.scale.y;
    const blob = new T.Mesh(shade, contact);
    blob.rotation.x = -Math.PI / 2;
    blob.position.y = .024;
    group.add(body, blob);
    scene.add(group);
    return { group, body, stop, driver, rotation, turn };
  }
  const player = build(null, 0);
  const others = new Map();
  return { player, others, build };
}
