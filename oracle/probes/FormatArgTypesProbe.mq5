// Original compile probe: simple-type restrictions for StringFormat/PrintFormat arguments.
class SampleClass
{
public:
   int value;
};
struct SampleStruct
{
   int value;
};
enum SampleEnum
{
   SAMPLE_VALUE
};
void OnStart()
{
   int arr[2] = {1, 2};
   SampleStruct value;
   SampleClass object;
   SampleClass *pointer = new SampleClass();
   MqlDateTime dt;
   SampleEnum e = SAMPLE_VALUE;
   StringFormat("%d", arr);
   StringFormat("%d", value);
   StringFormat("%d", object);
   StringFormat("%d", pointer);
   StringFormat("%d", dt);
   StringFormat("%d", e);
   StringFormat("%s", NULL);
   PrintFormat("%d", arr);
   PrintFormat("%d", pointer);
   delete pointer;
}
