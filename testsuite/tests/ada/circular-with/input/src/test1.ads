with Test2;

package Test1 is

    type T is new Integer;

    function Convert (I : Test2.T) return T is (T (I));

end Test1;
