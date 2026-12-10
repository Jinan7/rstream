'use client'
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "@/components/ui/carousel";
import WatchButton from "@/app/(with_nav)/_components/watch_button";
import DownloadButton from "@/app/(with_nav)/_components/download_button";
import Autoplay from "embla-carousel-autoplay"
import { Dot, Download, Play } from "lucide-react";
import Banner from "@/app/(with_nav)/_components/banner";
import LeftIconButton from "@/app/(with_nav)/_components/left_icon_button";
import RightIconButton from "@/app/(with_nav)/_components/right_icon_button";
import { useEffect, useState } from "react";
import { getMovies } from "../../_lib/api";
import prettyMilliseconds from "pretty-ms";

export default function BannerCarouselWeb({ children, type }) {

    let [movies, setMovies] = useState([])
    let [api, setApi] = useState()
    let [currentBanner, setCurrentBanner] = useState(0)

    useEffect(() => {
        (async () => {     
            let data = await getMovies({
                category: "new",
                limit: 5
            });
            setMovies(data.movies)
        })()
    }, [])


    useEffect(() => {

        setCurrentBanner(api?.selectedSnap ?? 0)
        api?.on("settle", (event) => {
            setCurrentBanner(event.selectedScrollSnap())
        })

    },[api])

    return (
        <div className="rounded-[8px] overflow-hidden">
            <Carousel 
                orientation="vertical" className="bg-blue-300 w-full"
                opts={{
                    loop: true,
                }}
                plugins={[
                    Autoplay({
                        delay: 30000
                    })
                ]}
                setApi={setApi}
            >
                <CarouselContent className="h-[512px] rounded-md -mt-0">
                    {
                        movies.map( data => 
                            <CarouselItem key={data.id} className="basis-1/1 pt-0 rounded-md">
                                <Banner 
                                    image_url={data.bannerUrl}
                                />
                            </CarouselItem>
                        )
                    }
            
                </CarouselContent>
                <CarouselPrevious className="top-3/10 left-auto right-4"/>
                <CarouselNext className="bottom-3/10 left-auto right-4"/>
        

                <div className="absolute bottom-4 left-4 w-6/10 flex flex-col gap-6">
                    <div className="movie-info flex flex-col gap-4">
                        <div className="flex flex-col gap-3">
                            <h1 className="text-rsurface-text text-[25px] font-extrabold">{movies[currentBanner]?.title}</h1>
                            <div className="movie-meta-data flex flex-row items-center gap-1.5">
                                <p className="text-rsurface-text">{new Date(movies[currentBanner]?.releaseDate ?? Date.now())?.getFullYear()}</p>
                                <Dot className="text-white"/>
                                <p className="text-rsurface-text">{prettyMilliseconds((movies[currentBanner]?.duration ?? 0)* 60 * 1000)}</p>
                                {/* <Dot className="text-white"/>
                                <p className="text-rsurface-text">{`RT: ${movies[currentBanner]?.rating}`}%</p> */}
                            </div>
                        </div>
                        <p className="movie-summary text-rsecondary-text text-[16px]">{movies[currentBanner]?.summary}</p>      
                    </div>
                    <div className="banner-buttons flex flex-row gap-4">
                        <WatchButton type={type} id={movies[currentBanner]?.id}/>
                        <DownloadButton/>
                        
                    </div>
                </div>
            </Carousel>
        </div>
        
    )
}