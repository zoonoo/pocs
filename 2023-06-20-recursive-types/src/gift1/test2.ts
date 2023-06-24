import { Chocolate, Gift } from "./types";

export const wolfHall = { title: "Wolf Hall", price: 20 };

export const yummyChocolate: Chocolate = {
  type: "SeventyPercent",
  price: 5,
};

export const birthdayPresent: Gift = {
  kind: "WithACard",
  message: "Happy Birthday!",
  value: {
    kind: "Wrapped",
    value: {
      kind: "Book",
      value: wolfHall,
    },
    style: "HappyBirthday",
  },
};

export const christmasPresent: Gift = {
  kind: "Wrapped",
  value: {
    kind: "Boxed",
    value: {
      kind: "Chocolate",
      value: yummyChocolate,
    },
  },
  style: "Christmas",
};

function description(gift: Gift): string {
  switch (gift.kind) {
    case "Book":
      return `A book called ${gift.value.title}`;
    case "Chocolate":
      return `A ${gift.value.type} chocolate`;
    case "Wrapped":
      return `(${description(gift.value)}) wrapped in "${gift.style}" paper`;
    case "Boxed":
      return `(${description(gift.value)}) in a box`;
    case "WithACard":
      return `(${
        description(gift.value)
      }) with a card saying "${gift.message}"`;
    default:
      "";
  }
  return "";
}

console.log(description(birthdayPresent));

console.log(description(christmasPresent));
