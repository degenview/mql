// Original MetaEditor probe 2: literal, zero, cast, enum expression and sizeof array bounds.
enum FixedSize2 { FIXED2_FOUR = 4, FIXED2_EIGHT = 8 };
#define MACRO_EXPR (2 + 2)
#define MACRO_SIZE2 4
const int G2_CONST = 4;
int arr_literal4[4];
int arr_expr[2 + 2];
int arr_enum_expr[FIXED2_FOUR + 1];
int arr_macro_expr[MACRO_EXPR];
int arr_sizeof_expr[sizeof(double) * 2];
int arr_cast[(int)4];
int arr_zero[0];
int arr_negative[-2];
int arr_const[G2_CONST];
int arr_float[4.5];
int arr_bool[true ? 4 : 2];
int arr_string["4"];
void Probe()
{
   int local_literal4[4];
   int local_expr[2 + 2];
   int local_enum_expr[FIXED2_EIGHT - 1];
   int local_macro_expr[MACRO_EXPR];
   int local_sizeof_expr[sizeof(double) * 2];
   int local_cast[(int)4];
   int local_zero[0];
   int local_negative[-2];
   int local_float[4.5];
   int local_bool[true ? 4 : 2];
   Print(ArraySize(local_literal4), ArraySize(local_expr), ArraySize(local_enum_expr), ArraySize(local_macro_expr), ArraySize(local_sizeof_expr), ArraySize(local_cast), ArraySize(local_zero), ArraySize(local_negative), ArraySize(local_float), ArraySize(local_bool));
}
void OnStart()
{
   Probe();
}
