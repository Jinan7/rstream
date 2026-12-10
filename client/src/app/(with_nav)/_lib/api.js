import { api } from "@/lib/axios"

const getGenres = async function() {

    let response = await api.get("/genres")
    return response.data
       
}

const getMovies = async function (params) {
    
    let response = await api.get("/movies", {
        params:params
    })

    return response.data
}


export { getGenres, getMovies }
