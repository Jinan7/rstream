import { Play } from "lucide-react";
import Link from "next/link";

export default function MovieCardPortrait({ data, className, tv }) {

    let { portraitUrl, title,  releaseDate} = data;

    return (
        <div className="rounded-[8px] overflow-hidden border-b-[2px] border-[1px] border-[#e3e1d1]" >
            <Link href={`./watch/${tv}/${data.id}`}>
                <div className={`relative ${className} bg-origin-border bg-cover overflow-hidden`}
                style={{
                    "background": `url(${portraitUrl}) center/cover no-repeat`,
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