'use client'
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "@/components/ui/carousel";
import MovieCard from "./movie_card";
import MovieCardPortrait from "./movie_card_portrait";
import { useEffect, useState } from "react";
import { getMovies } from "../_lib/api";

export default function MovieSectionCarousel({type, aspect, className, data, params }) {

    let [movies, setMovies] = useState([])
    useEffect(() => {

        (async () => {
            
            let data = await getMovies(params);
            console.log(data.movies)
            setMovies(data.movies)
        })()
    }, [])

    // const movies = [
    //     {
    //         id: 1,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 2,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 3,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 4,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 5,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 6,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 7,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 8,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 9,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 10,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 11,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 12,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 13,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
    //     {
    //         id: 14,
    //         image_url:"/images/avatar_fire_and_ash.jpg",
    //         title:"Money Heist",
    //         year:2019,
    //     },
      
    // ]
    return (
        <Carousel
            orientation="horizontal" className=" w-full"
            opts={{
                align: "start",
                loop: true,
            }}
    
        >
            <CarouselContent className="">
                {
                    movies.map( data => 
                        <CarouselItem key={data.id} className={`${className}`}>
                            {
                                aspect === "aspect-16/9" ?
                                <MovieCard data={data} className={aspect}/> :
                                <MovieCardPortrait data={data} className={aspect}/>
                            }
                        </CarouselItem>
                    )
                }
            </CarouselContent>
            <CarouselPrevious className="left-4"/>
            <CarouselNext className="right-4"/>
    

        </Carousel>
    )
}