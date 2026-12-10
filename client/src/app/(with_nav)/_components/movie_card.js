import { Play } from "lucide-react";
import IconBackground from "./icon_background";
import Link from "next/link";

export default function MovieCard({ data, className, tv }) {

    let { bannerUrl, title,  releaseDate} = data;

    return (
        <div className="rounded-[8px] overflow-hidden border-[1px] border-rborder">
            <Link href={`./watch/${tv}/${data.id}`}>
                    <div className={`relative ${className} bg-origin-border bg-cover overflow-hidden`}
                style={{
                    "background": `url(${bannerUrl}) center/cover no-repeat`,
                }}
                >
                </div>
                <div className="flex flex-col px-[8px] py-[10px]">
                    <p className="text-[14px] font-semibold">{title}</p>
                    <p className="text-[10px]">{releaseDate}</p>
                </div>
            </Link>  
        </div>
    )
}