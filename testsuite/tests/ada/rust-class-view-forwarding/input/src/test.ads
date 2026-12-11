package Test is

   type Value is record
      V : Integer := 1;
   end record;

   type Root is tagged record
      A : Integer;
      Item, Part_Mut : Value;
   end record;

   type Child is new Root with record
      Part : Value;
   end record;

   procedure Get_A_Mut (Self : in out Child; New_A : Integer);

   type Reader is new Root with null record;

   function Get_A_Mut (Self : Reader) return Integer;

   type Holder is record
      Contents : Child;
   end record;

   type Child_Array is array (Positive range <>) of Child;
   type Reader_Array is array (Positive range <>) of Reader;

end Test;
