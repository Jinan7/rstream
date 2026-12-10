import { Play } from "lucide-react";

export default function ForYouCard({ data, className }) {

    let { bannerUrl, title, releaseDate } = data;

    return (
        <div className="flex gap-[20px]">
            <div className="aspect-video w-70 rounded-[4px] shrink-0"
                style={{
                    background: `url(${bannerUrl}) center/cover no-repeat`
                }}
            />
            <div className="flex flex-col gap-[4px]">
                <p className="text-[14px] font-bold">{title}</p>
                <p className="text-[14px]">{releaseDate}</p>
            </div>
        </div>
        
    )
}