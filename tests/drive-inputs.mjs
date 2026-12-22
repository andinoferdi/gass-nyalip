import { createRace, advance, road } from "../src/game/race.mjs";

export function driveInputs() {
  const controls=[];
  const g = createRace();
  while (g.status === "racing" && g.time < 110) {
    const gap = car => car.s - g.s;
    const next = g.cars.find(c => !c.rival && c.speed > 0 && gap(c)>-6 && gap(c)<68);
    const opposite = g.cars.find(c => c.speed<0 && gap(c)>-6 && gap(c)<145);
    const wait = next && gap(next)>10 && opposite &&
      (gap(opposite)+6)/(g.speed-opposite.speed)<(gap(next)+12)/Math.max(1,g.speed-next.speed)+.55;
    const target = next && !wait && gap(next)<46 ? -1.24 : 1.35;
    const speedLimit = wait ? Math.max(next.speed, (gap(next)-7)*.77) : 36;
    const tight = Math.abs(road(g.s+23).k) * g.speed**2;
    const throttle = g.speed<speedLimit && tight<4.45 && Math.abs(g.x-target)<2.5 && !wait;
    const brake = g.speed>speedLimit+1 || tight>7.5 || (Math.abs(g.x-target)>2 && tight>5.5);
    const aim = (target-g.x)*1.38 - g.lateral*.64 + .045*g.speed**2*road(g.s).k;
    const steer = Math.abs(aim)>.27 ? Math.sign(aim) : 0;
    controls.push({throttle, brake, steer});
    for(let j=0;j<12;j++) advance(g,{throttle,brake,steer});
  }
  return {controls, g};
}
