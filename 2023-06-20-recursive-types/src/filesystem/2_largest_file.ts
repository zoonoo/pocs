import { none, Option, some } from "fp-ts/Option";
import { CataFS, D, F, FS, readme, src } from "./types";

type r = Option<F>;

let cataFS: CataFS<r> = (
  fFile: (file: F) => r,
  fDir: (name: string, size: number, subfiles: r[]) => r,
) =>
(item) => {
  let recurse = cataFS(fFile, fDir);
  switch (item.type) {
    case "File":
      return fFile(item);
    case "Directory":
      let { name, dirSize } = item;
      let listOfRs = item.subitems.map(recurse);
      return fDir(name, dirSize, listOfRs);
  }
};

let largestFile = (fs: FS): Option<F> => {
  let fFile = (file: F): r => some(file);
  let fDir = (name: string, size: number, subfiles: r[]): r => {
    if (subfiles.length === 0) return none;
    let largest = subfiles.reduce((acc, curr) => {
      if (curr._tag === "None") return acc;
      if (acc._tag === "None") return curr;
      return acc.value.fileSize > curr.value.fileSize ? acc : curr;
    }, subfiles[0]);
    return largest;
  };
  return cataFS(fFile, fDir)(fs);
};

console.log(largestFile(readme));
console.log(largestFile(src));
