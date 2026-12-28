// Original MetaEditor warning probe: empty controlled statements.
void OnStart()
{
   bool c = true;
   if(c);
   if(c) ;
   if(c)
      ;
   if(c) ; else ;
   if(c) ; else {}
   if(c) ; else Print(1);
   if(c) {} else ;
   if(c) { ; }
   if(c) Print(1); else ;
   if(c); ;
   while(c);
   for(;;);
   if(c) if(c);
   if(c) { if(c); }
   if(c) {}
   if(c) { } else { }
}
