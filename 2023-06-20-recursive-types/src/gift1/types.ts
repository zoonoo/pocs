export type Book = {
  title: string;
  price: number;
};

export type ChocolateType = "Dark" | "Milk" | "SeventyPercent";

export type Chocolate = {
  type: ChocolateType;
  price: number;
};

export type WrappingPaperStyle = "HappyBirthday" | "Christmas" | "SolidColor";

export type Gift = 
  | { kind: "Book"; value: Book }
  | { kind: "Chocolate"; value: Chocolate }
  | { kind: "Wrapped"; value: Gift; style: WrappingPaperStyle }
  | { kind: "Boxed"; value: Gift }
  | { kind: "WithACard"; value: Gift; message: string };
