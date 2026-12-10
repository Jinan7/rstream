'use client'
import { useEffect, useRef, useState } from "react";
import EpisodeCard from "../../_components/episode_card";
import ForYouCard from "../../_components/for_you_card";
import WatchResponsive from "../../responsive";
import { getMovie } from "@/app/(with_nav)/admin/movies/edit/[id]/lib/api";
import { getMovies } from "@/app/(with_nav)/_lib/api";
import Hls from "hls.js/dist/hls.js";

export default function Watch({ params }) {

    let [movie, setMovie] = useState({})
    let [forYou, setForYou] = useState([])
    let videoRef = useRef(null)
    useEffect(() => {

        (async () => {
            let {id} = await params
            let data = await getMovie(id)
            
            setMovie(data)
        })()
        
    }, [])

    useEffect(() => {
        (async () => {

            if (!movie.genres) return

            let params = {
                genre: movie?.genres[0] ?? "action",
                limit: 10
            }
            let data = await getMovies(
                params
            )

            setForYou(data.movies)
        })()
    }, [movie])

    useEffect(() => {
        (async () => {

            if (!movie?.hlsUrl) return 
            if (!videoRef.current) return

            if (Hls.isSupported()) {
                
                let hls = new Hls()
                hls.loadSource(movie?.hlsUrl)
                hls.attachMedia(videoRef.current)
            } 
        })()
    }, [movie])
    return (
        <div>
            <div className="flex flex-row gap-[20px] ">
                <div className="">
                    <div className="border-rborder border-[1px] rounded-[2px] bg-white">
                        <video 
                            ref={videoRef}
                            controls
                            poster={`${movie?.bannerUrl}`}
                            className="h-[680px] aspect-video bg-black controls"
                        />
                        <div className="px-[20px] py-[12px]">
                            <p className="font-bold text-[20px]">{movie?.title}</p>
                        </div>
                    </div>
                </div>
                <div className="flex flex-col gap-[20px] min-w-[400px] grow">
                    
                    <div className="flex flex-col gap-[20px]">
                        <p className="font-bold">For you</p>
                        <div className="flex flex-col gap-[20px]">
                            {
                                forYou.map((movie) => {
                                    return <ForYouCard key={movie.id} data={movie}/>
                                })
                            }
                            
                        </div>
                    </div>
                </div>
                
            </div>
        </div>
    )
}