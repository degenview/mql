// Original MetaEditor warning probe: empty condition recovery.
void a()
{
   if () Print("yes");
}
void b()
{
   if () ;
}
void c()
{
   if () {}
}
void d()
{
   if ( ) { Print("x"); }
}
void OnStart()
{
}
