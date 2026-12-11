package body Test is

   procedure Get_A_Mut (Self : in out Child; New_A : Integer) is
   begin
      Self.A := New_A;
   end Get_A_Mut;

   function Get_A_Mut (Self : Reader) return Integer is
   begin
      return Self.A + 100;
   end Get_A_Mut;

end Test;
