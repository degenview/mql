// Original MetaEditor probe 2: class template instantiation validity and typed members.
template <typename T>
class Box
{
public:
   T value;
   Box() {}
   Box(T v) { value = v; }
   T get() { return value; }
   void set(T v) { value = v; }
};

template <typename T>
class NeverUsed
{
public:
   T twice(T x) { return x + x; }
   T missing() { return nope; }
};

template <typename T>
class UsesMissing
{
public:
   T value;
   T bad() { return value.nope; }
};

template <typename T>
class GenericMath
{
public:
   T add(T a, T b) { return a + b; }
   T mul(T a, T b) { return a * b; }
};

struct SamplePoint
{
   int x;
};

void Valid()
{
   Box<int> i;
   Box<double> d(1.5);
   Box<int> c(2);
   i.set(1);
   i.set(1.5);
   i.set("x");
   string si = i.get();
   Box<SamplePoint> p;
   GenericMath<int> gi;
   int x = gi.add(1, 2);
   Print(d.get(), c.get(), si, p.value.x, x);
}

void Start2()
{
}
