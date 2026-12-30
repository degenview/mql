// Original MetaEditor probe 3: template body validation, value semantics and arity.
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
class Holder
{
public:
   T value;
   T get() { return value; }
   void set(T v) { value = v; }
};

struct SampleStruct
{
   int x;
};

class SampleClass
{
public:
   int x;
};

void Use()
{
   NeverUsed<int> never;
   int a = never.twice(2);
   UsesMissing<int> missing;
   Holder<SampleStruct> hs;
   SampleStruct sv;
   hs.set(sv);
   SampleStruct sv2 = hs.get();
   Holder<SampleClass> hc;
   SampleClass cv;
   hc.set(cv);
   SampleClass cv2 = hc.get();
   Print(a, missing.value, sv2.x, cv2.x);
}

void OnStart()
{
   Use();
}
