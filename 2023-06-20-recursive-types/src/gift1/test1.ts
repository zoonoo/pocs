import { Chocolate, Gift } from "./types";

let myChocolate: Chocolate = {
  type: "Milk",
  price: 2.99,
};

let myGift: Gift = {
  kind: "Wrapped",
  value: {
    kind: "Chocolate",
    value: myChocolate,
  },
  style: "HappyBirthday",
};

console.log(myGift);
