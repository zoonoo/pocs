import { none, Option, some } from "fp-ts/lib/Option";

type Product = Bought | Made;

type Bought = {
  type: "Bought";
  name: string;
  weight: number;
  vendor: Option<string>;
};

type Made = {
  type: "Made";
  name: string;
  weight: number;
  components: Component[];
};

type Component = {
  quantity: number;
  product: Product;
};

let label: Bought = {
  type: "Bought",
  name: "label",
  weight: 1,
  vendor: some("ACME"),
};

let bottle: Bought = {
  type: "Bought",
  name: "bottle",
  weight: 2,
  vendor: some("ACME"),
};

let formulation: Bought = {
  type: "Bought",
  name: "formulation",
  weight: 3,
  vendor: none,
};

let shampoo: Made = {
  type: "Made",
  name: "shampoo",
  weight: 10,
  components: [
    { quantity: 1, product: formulation },
    { quantity: 1, product: bottle },
    { quantity: 2, product: label },
  ],
};

let twoPack: Made = {
  type: "Made",
  name: "twoPack",
  weight: 5,
  components: [{ quantity: 2, product: shampoo }],
};

export type CataProduct<R> = (
  fBought: (p: Bought) => R,
  fMade: (p: Made) => R,
) => (p: Product) => R;
