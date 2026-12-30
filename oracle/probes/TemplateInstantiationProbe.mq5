// Original MetaEditor probe: class template instantiation validation.
template <typename T>
class Box
{
public:
   T value;
   Box() {}
   Box(T v) { value = v; }
   T get() { return value; }
   void set(T v) { value = v; }
   T twice(T v) { return v + v; }
};

class Plain
{
public:
   int x;
};

void UseBox()
{
   Box<int> i;
   i.set(42);
   int x = i.get();
   i.value = 1;
   int y = i.value;
   Box<double> d;
   d.set(1.5);
   double z = d.get();
   Box<string> s;
   s.set("hi");
   string w = s.get();
   int from_string = s.get();
   Box<int> bad;
   bad.value = 1.5;
   bad.value = "x";
   string bad_field = bad.value;
   bad.nope = 1;
   int q = bad.nope();
   int t = i.twice(2);
   string ts = s.twice("a");
   Box<Plain> p;
   Plain pv;
   p.set(pv);
   Plain pv2 = p.get();
   p.twice(pv);
   Print(x, y, z, w, from_string, bad_field, q, t, ts, pv2.x);
}

void OnStart()
{
   UseBox();
   Box<int> box;
   Print(box.value);
}
