// Offline processing. Keep raw Poly Haven maps and the four Terrarium PNGs in the build cache.
import {createRequire} from "node:module";
import {writeFileSync} from "node:fs";
const sharp = createRequire(import.meta.url)("sharp");
const cache=".next/cache/gass-source/";
const dest="public/pass/";
const groups={
  outcrop:"namaqualand_cliff_01",escarpment:"namaqualand_cliff_02",
  slab:"namaqualand_boulder_05",rubble:"namaqualand_boulders_01",
  rooibos:"wild_rooibos_bush",scrub:"shrub_02",oats:"grass_medium_01",didelta:"didelta_spinosa"
};
for(const [name,id] of Object.entries(groups)){
  const rock=["outcrop","escarpment","slab","rubble"].includes(name);
  const large=["outcrop","escarpment"].includes(name);
  const path=cache+"textures/"+id+"_";
  const read=(suffix,size)=>sharp(path+suffix+".jpg").resize(size,size);
  const size=large?2048:name==="rubble"?512:1024;
  const map=read(name==="oats"?"dry_diff_1k":large?"diff_2k":"diff_1k",size);
  const color=await map.removeAlpha().raw().toBuffer();
  const ao=await read("arm_1k",size).extractChannel(0).raw().toBuffer();
  for(let i=0;i<color.length;i++) {
    const factor=(.49+.51*ao[Math.floor(i/3)]/255)*(rock?1.16:1.17);
    color[i]=Math.min(255,Math.round(color[i]*factor));
  }
  const final=sharp(color,{raw:{width:size,height:size,channels:3}});
  if(!rock&&name!=="didelta") {
    const mask=await read("alpha_1k",size).extractChannel(0).raw().toBuffer();
    final.joinChannel(mask,{raw:{width:size,height:size,channels:1}});
  }
  await final.webp({quality:large?89:85}).toFile(dest+name+".webp");
  if(rock) await read("nor_gl_1k",large?1024:512).webp({quality:88}).toFile(dest+name+"-n.webp");
}
await sharp(cache+"skinNormal.jpg").webp({quality:93}).toFile(dest+"skin-n.webp");

// Terrarium stores signed heights in red and green and fractional metres in blue.
const heights=Buffer.alloc(512*512*2);
for(const x of [662,663]) for(const y of [1601,1602]){
  const rgb=await sharp(cache+"terrain-"+x+"-"+y+".png").removeAlpha().raw().toBuffer();
  for(let j=0;j<256;j++) for(let i=0;i<256;i++){
    const k=3*(j*256+i);
    const h=rgb[k]*256+rgb[k+1]+rgb[k+2]/256-32768;
    heights.writeInt16LE(Math.round(h*8),2*((j+256*(y-1601))*512+i+256*(x-662)));
  }
}
writeFileSync(dest+"santa-lucia.dem",heights);
console.log("Packed terrain and maps for",Object.keys(groups).join(", "));
