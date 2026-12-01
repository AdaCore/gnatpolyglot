package Test is

   type Value is record
      V : Integer := 1;
   end record;

   type Pair is record
      V_1, V_2 : Value;
   end record;

   type Nested is record
      Pair : Test.Pair;
   end record;

   type Nested_Array is array (Positive range <>) of Nested;

   function Init_Pair (L, R : Integer) return Pair;

   procedure Bump (Amount : Integer; Target : in out Value);

   function Read_V_1 (Index : Positive; Arr : Nested_Array) return Integer;

end Test;
