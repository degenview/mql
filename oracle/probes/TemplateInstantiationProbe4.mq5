// Original MetaEditor probe 4: class template arity and unknown argument.
template <typename T>
class Box
{
public:
   T value;
};

void Use()
{
   Box<int, double> two;
   Box noargs;
   Box<MissingType> bad;
   Box<int> good;
   Print(good.value);
}

void OnStart()
{
   Use();
}
