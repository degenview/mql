// Original MetaEditor probe: const and vector array bounds in global and local scopes.
const int G = 4;
const int G2 = 2 * 2;
const int GZero = 0;
enum FixedSize { FIXED_FOUR = 4, FIXED_EIGHT = 8 };
#define MACRO_SIZE 4
int geo[4 + 2];
int genum[FIXED_FOUR];
int gmac[MACRO_SIZE];
int gsizeof[sizeof(int)];
int gconst1[G];
int gconst2[G2];
int gzero[GZero];
int gneg[-2];
int ginvalid[G + 1];

void Check()
{
   const int L = 4;
   const int L2 = 2 * 2;
   const int LZero = 0;
   static const int SL = 3;
   int local_literal[4];
   int local_expr[2 + 3];
   int local_enum[FIXED_EIGHT];
   int local_macro[MACRO_SIZE];
   int local_sizeof[sizeof(int)];
   int local_const1[L];
   int local_const2[L2];
   int local_static[SL];
   int local_zero[LZero];
   int local_neg[-2];
   int local_invalid[L + 1];
   Print(ArraySize(local_literal), ArraySize(local_expr), ArraySize(local_enum), ArraySize(local_macro), ArraySize(local_sizeof), ArraySize(local_const1), ArraySize(local_const2), ArraySize(local_static), ArraySize(local_zero), ArraySize(local_neg), ArraySize(local_invalid));
}

void OnStart()
{
   Check();
}
