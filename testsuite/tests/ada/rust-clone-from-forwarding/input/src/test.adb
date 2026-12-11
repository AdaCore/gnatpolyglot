package body Test is

   procedure Clone_From (Self : in out Counter; Amount : Integer) is
   begin
      Self.Count := Amount;
   end Clone_From;

end Test;
