'use client'
import { getGenres } from "./_lib/api"
import PseudoSideBar from "./_components/pseudo_sidebar"
import ResponsiveBannerCarousel from "./_responsive/banner_carousel"
import MovieSection from "./_components/movie_section"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Sidebar } from "lucide-react"
import SideBarToggle from "./_components/sidebar_toggle"
import { useState } from "react"
import MovieGenres from "./_components/movie_genres"

export default function Home() {

  let landscape = "basis-2/3 sm:basis-1/2 md:basis-2/5 lg:basis-1/3 xl:basis-2/7"
  let portrait = "basis-2/12 sm:basis-2/13 md:basis-2/14 lg:basis-2/15 xl:basis-2/16"
  let data = [
    {
        key: 1,
        section_name: "New",
        className: landscape,
        aspect: "aspect-16/9",
        params: {
            category: "new",
            limit: 20,
        }
    },
    {
        key: 2,
        section_name: "Adventure",
        className: portrait,
        aspect: "aspect-9/16",
        params: {
            genre: "adventure",
            limit: 20,
        }
    },
    {
        key: 3,
        section_name: "Action",
        className: portrait,
        aspect: "aspect-9/16",
        params: {
            genre: "action",
            limit: 20,
        }
    },
    {
        key: 4,
        section_name: "Popular",
        className: landscape,
        aspect: "aspect-16/9",
        params: {
            category: "popular",
            limit: 20,
        }
    },
    {
        key: 5,
        section_name: "Comedy",
        className: portrait,
        aspect: "aspect-9/16",
        params: {
            genre: "comedy",
            limit: 20,
        }
    },
    {
        key: 6,
        section_name: "Drama",
        className: portrait,
        aspect: "aspect-9/16",
        params: {
            genre: "drama",
            limit: 20,
        }
    },
    {
        key: 7,
        section_name: "Anime",
        className: portrait,
        aspect: "aspect-9/16",
        params: {
            genre: "anime",
            limit: 20,
        }
    },
  ]

  let [showSideBar, setShowSideBar]  = useState(false)
  const handleToggleSideBar = () => setShowSideBar(!showSideBar)
  return (
    <div className="h-full">
        <div className="border-[1px] border-y-[#e3e1d1] flex h-[40px] sticky top-[52px] z-98 bg-[#f9f9f9]">
            <div className="mx-[16px] flex items-center">
                <SideBarToggle visible={showSideBar} onClick={handleToggleSideBar}/>  
            </div>
            <div className="w-full max-w-full overflow-auto scrollbar-none">
                <MovieGenres/>
            </div>
        </div>
        <div className="flex h-full">
            <div className={`sidebar w-[280px] self-stretch flex border-r-[#e3e1d1] border-r-[1px] ${showSideBar ? 'visible' : 'collapse'}`}>
                
            </div>
            <div className="w-full h-full flex justify-center">
                <main className="max-w-[1620px] mx-[48px] w-full mt-[20px]">
                    <ResponsiveBannerCarousel type={"movie"}/>
                    <div className="flex flex-col mt-[52px] gap-[20px]">
                
                        {
                            data.map(
                            category => <MovieSection key={category.key} label={category.section_name} className={category.className} aspect={category.aspect} params={category.params} type={"movie"}/>
                            )
                        }
                    </div> 
                </main>
            </div>
        </div>
    </div>
    
  )
}

