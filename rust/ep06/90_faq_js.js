const a = [1, 2, 2, 3];
for (const x of a) {
  if (x === 2) a.splice(a.indexOf(x), 1);
}
console.log(a);
