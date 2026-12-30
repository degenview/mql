// Original MT5 oracle probe: runtime error code for RuntimeErrorModZero.
void OnStart()
{
   Print("RERR_CASE RuntimeErrorModZero START");
   int b = 0; int a = 10 % b; Print("RERR_MOD_AFTER ", a);
   Print("RERR_CASE RuntimeErrorModZero END");
}
