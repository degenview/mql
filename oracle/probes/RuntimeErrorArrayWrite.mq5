// Original MT5 oracle probe: runtime error code for RuntimeErrorArrayWrite.
void OnStart()
{
   Print("RERR_CASE RuntimeErrorArrayWrite START");
   int a[2] = {1, 2}; int index = -1; a[index] = 3; Print("RERR_ARRAY_WRITE_AFTER");
   Print("RERR_CASE RuntimeErrorArrayWrite END");
}
