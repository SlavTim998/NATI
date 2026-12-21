package online.mnati.archive;
public class Smoke {
 public static void main(String[] args)throws Exception{
    String info=Core.run(args[0],1);
    if(!info.contains("День 3.csv"))throw new AssertionError(info);
    System.out.println(Core.run(args[0],2));
    System.out.println(Core.run(args[0],0));
    try{
        Core.run(args[1],1);
        throw new AssertionError("Damaged archive accepted");
    }catch(java.io.IOException expected){
        if(!expected.getMessage().contains("SHA-256"))throw expected;
        System.out.println("Corruption detected");
    }
 }
}
