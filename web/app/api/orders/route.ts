// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
import { NextResponse } from "next/server";
import { getOrders } from "@/lib/mt5";

export const dynamic = "force-dynamic";

export async function GET() {
  try {
    const data = await getOrders();
    return NextResponse.json(data);
  } catch (e) {
    return NextResponse.json({ error: String(e) }, { status: 502 });
  }
}
