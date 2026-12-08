with Test1;

package body Test2 is

    function Convert (I : Test1.T) return T is
    begin
        return T (I);
    end Convert;

end Test2;
