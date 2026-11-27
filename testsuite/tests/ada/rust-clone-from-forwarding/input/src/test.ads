package Test is

   type Counter is record
      Count : Integer := 0;
   end record;

   procedure Clone_From (Self : in out Counter; Amount : Integer);

   type Counter_Array is array (Positive range <>) of Counter;

end Test;
