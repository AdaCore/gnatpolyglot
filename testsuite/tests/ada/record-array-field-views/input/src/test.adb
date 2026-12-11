package body Test is

   function Init_Pair (L, R : Integer) return Pair is
   begin
      return ((V => L), (V => R));
   end Init_Pair;

   procedure Bump (Amount : Integer; Target : in out Value) is
   begin
      Target.V := Target.V + Amount;
   end Bump;

   function Read_V_1 (Index : Positive; Arr : Nested_Array) return Integer is
   begin
      return Arr (Index).Pair.V_1.V;
   end Read_V_1;

end Test;
