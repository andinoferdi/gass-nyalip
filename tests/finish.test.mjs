import { test } from "node:test";
import assert from "node:assert/strict";
import { driveInputs } from "./drive-inputs.mjs";

// A driver using only digital inputs, reconsidering every tenth of a second.
test("the full course can be won through ordinary driving inputs", () => {
  const {g} = driveInputs();
  assert.equal(g.status, "finished", JSON.stringify({s:g.s,x:g.x,cause:g.cause,time:g.time,
    traffic:g.cars.filter(c=>Math.abs(c.s-g.s)<25)}));
  assert.ok(g.passes>=6);
  assert.ok(g.won);
});
