/*
type FileSystemItem =
    | File of File
    | Directory of Directory
and File = {name:string; fileSize:int}
and Directory = {name:string; dirSize:int; subitems:FileSystemItem list}
*/

export type FS = F | D;

export type F = {
  type: "File";
  name: string;
  fileSize: number;
};

export type D = {
  type: "Directory";
  name: string;
  dirSize: number;
  subitems: FS[];
};

/*
let readme = File {name="readme.txt"; fileSize=1}
let config = File {name="config.xml"; fileSize=2}
let build  = File {name="build.bat"; fileSize=3}
let src = Directory {name="src"; dirSize=10; subitems=[readme; config; build]}
let bin = Directory {name="bin"; dirSize=10; subitems=[]}
let root = Directory {name="root"; dirSize=5; subitems=[src; bin]}
*/

export let readme: F = { type: "File", name: "readme.txt", fileSize: 1 };
export let config: F = { type: "File", name: "config.xml", fileSize: 2 };
export let build: F = { type: "File", name: "build.bat", fileSize: 3 };
export let src: D = {
  type: "Directory",
  name: "src",
  dirSize: 10,
  subitems: [readme, config, build],
};
export let bin: D = {
  type: "Directory",
  name: "bin",
  dirSize: 10,
  subitems: [],
};
export let root: D = {
  type: "Directory",
  name: "root",
  dirSize: 5,
  subitems: [src, bin],
};

/*
let rec cataFS fFile fDir item :'r =
    let recurse = cataFS fFile fDir
    match item with
    | File file ->
        fFile file
    | Directory dir ->
        let listOfRs = dir.subitems |> List.map recurse
        fDir (dir.name,dir.dirSize,listOfRs)
*/

export type CataFS<R> = (
  fFile: (f: F) => R,
  fDir: (name: string, dirSize: number, listofRs: R[]) => R,
) => (item: FS) => R;
