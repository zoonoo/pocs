import { CataFS, D, F, FS, readme, root, src } from "./types";

type r = number;

let cataFS: CataFS<r> = (fFile, fDir) => (item) => {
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

/*
let totalSize fileSystemItem =
    let fFile (file:File) =
        file.fileSize
    let fDir (name,size,subsizes) =
        (List.sum subsizes) + size
    cataFS fFile fDir fileSystemItem
*/

let totalSize = (fs: FS) => {
  let fFile = (file: F): r => file.fileSize;
  let fDir = (name: string, size: number, subsizes: r[]): r => {
    return subsizes.reduce((acc, curr) => acc + curr, 0) + size;
  };
  return cataFS(fFile, fDir)(fs);
};

console.log(totalSize(readme));
console.log(totalSize(src));
console.log(totalSize(root));
